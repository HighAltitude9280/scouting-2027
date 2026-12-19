mod common;
use common::{base, pit};
use scouting_core::codec::{decode_bundle, encode_bundle, encode_record_qr, merge_matches, merge_pits, Bundle, QrAssembler, DEFAULT_QR_MAX};
use scouting_core::records::{Alliance, Piece, Shot, ShotPhase};
use scouting_core::shots::{apply_shots, DEFAULT_BURST_GAP_MS};
use scouting_core::{MatchRecord, PitRecord};

fn rec(id: &str, updated: &str) -> MatchRecord {
    MatchRecord { match_label: "Q1".into(), alliance: Some(Alliance::Blue), team_number: Some(22572), updated_at: updated.into(), ..base(id) }
}

#[test]
fn qr_round_trips_a_record_through_one_or_more_payloads() {
    let r = MatchRecord { notes: "Se atora en bordes — ñ".into(), ..rec("abc", "2026-12-18T10:00:00Z") };
    let mut asm = QrAssembler::new();
    let mut out = None;
    for part in encode_record_qr(&r, DEFAULT_QR_MAX).unwrap() {
        out = asm.add(&part).unwrap();
    }
    assert_eq!(out, Some(r));
}

#[test]
fn qr_splits_a_long_record_into_parts_that_each_fit_in_any_order() {
    let shots: Vec<Shot> = (0..400)
        .map(|i| Shot { t: 1_734_500_000_000.0 + f64::from(i) * 997.0, phase: ShotPhase::Teleop, made: i % 3 != 0, piece: (i % 3 != 0).then_some(Piece::Pollen) })
        .collect();
    let r = apply_shots(&MatchRecord { shots, notes: "x".repeat(3000), ..rec("long", "2026-12-18T10:00:00Z") }, DEFAULT_BURST_GAP_MS);
    let parts = encode_record_qr(&r, 800).unwrap();
    assert!(parts.len() > 1);
    assert!(parts.iter().all(|p| p.len() <= 800));
    let mut asm = QrAssembler::new();
    let results: Vec<_> = parts.iter().rev().map(|p| asm.add(p).unwrap()).collect();
    assert!(results[..results.len() - 1].iter().all(Option::is_none));
    assert_eq!(results.last().unwrap().as_ref(), Some(&r));
    assert_eq!(asm.progress("long"), Some((parts.len(), parts.len())));
}

#[test]
fn qr_rejects_text_that_is_not_ours() {
    assert!(QrAssembler::new().add("https://example.com").is_err());
}

#[test]
fn qr_from_the_typescript_app_reads_in_rust_and_compresses_identically() {
    let fx: serde_json::Value = serde_json::from_str(include_str!("fixtures/js-qr.json")).unwrap();
    // Same algorithm both ways: Rust compresses the JS JSON to the exact JS string.
    assert_eq!(lz_str::compress_to_encoded_uri_component(fx["json"].as_str().unwrap()), fx["compressed"].as_str().unwrap());
    let mut asm = QrAssembler::new();
    let mut out = None;
    for p in fx["parts"].as_array().unwrap().iter().rev() {
        out = asm.add(p.as_str().unwrap()).unwrap().or(out);
    }
    let expected: MatchRecord = serde_json::from_str(fx["json"].as_str().unwrap()).unwrap();
    assert_eq!(out, Some(expected.clone()));
    assert_eq!(expected.notes, "Defiende fuerte — se atoró en el muro; ñ y \"comillas\"");
}

#[test]
fn bundle_round_trips_matches_and_pits_with_photos() {
    let mut p = PitRecord { team_number: Some(24094), photo_files: vec!["a.jpg".into()], ..pit() };
    p.photos.insert("a.jpg".into(), "data:image/jpeg;base64,AAAA".into());
    let b = Bundle { matches: vec![rec("1", "t1")], pits: vec![p] };
    assert_eq!(decode_bundle(&encode_bundle(&b, "2026-12-18T12:00:00Z")).unwrap(), b);
}

#[test]
fn bundle_rejects_files_from_something_else() {
    let e = decode_bundle(r#"{"hello":1}"#).unwrap_err();
    assert!(e.0.contains("archivo"), "{e}");
}

#[test]
fn merge_adds_new_ids_keeps_newer_copy_and_never_duplicates() {
    let mine = [rec("a", "2026-12-18T10:00:00Z"), MatchRecord { notes: "old".into(), ..rec("b", "2026-12-18T10:00:00Z") }];
    let incoming = [
        MatchRecord { notes: "new".into(), ..rec("b", "2026-12-18T11:00:00Z") },
        rec("c", "2026-12-18T09:00:00Z"),
        MatchRecord { notes: "stale".into(), ..rec("a", "2026-12-18T09:00:00Z") },
    ];
    let m = merge_matches(&mine, &incoming);
    let got: Vec<(&str, &str)> = m.records.iter().map(|r| (r.record_id.as_str(), r.notes.as_str())).collect();
    assert_eq!(got, [("a", ""), ("b", "new"), ("c", "")]);
    assert_eq!((m.added, m.updated, m.unchanged), (1, 1, 1));
    assert_eq!(merge_matches(&m.records, &m.records).records.len(), 3);
}

#[test]
fn merge_pits_by_event_and_team_newer_wins() {
    let p = |team: u32, updated: &str, notes: &str| PitRecord { team_number: Some(team), updated_at: updated.into(), notes: notes.into(), ..pit() };
    let m = merge_pits(&[p(1, "t1", "x")], &[p(1, "t2", "y"), p(2, "t1", "z")]);
    let got: Vec<(Option<u32>, &str)> = m.records.iter().map(|r| (r.team_number, r.notes.as_str())).collect();
    assert_eq!(got, [(Some(1), "y"), (Some(2), "z")]);
}

#[test]
fn pit_qr_round_trips_without_photos_and_match_reader_refuses_it() {
    let mut p = PitRecord { team_number: Some(2694), team_name: "Botbusters".into(), notes: "intake bueno".into(), photo_files: vec!["a.jpg".into()], updated_at: "2026-12-19T10:00:00Z".into(), ..pit() };
    p.photos.insert("a.jpg".into(), "data:image/jpeg;base64,AAAA".into());
    let parts = scouting_core::codec::encode_pit_qr(&p, DEFAULT_QR_MAX).unwrap();
    assert!(parts[0].starts_with(&format!("HP1|{}|1|", p.key())), "{}", parts[0]);
    let mut asm = QrAssembler::new();
    let mut out = None;
    for part in parts.iter().rev() {
        out = asm.add_any(part).unwrap();
    }
    let expected = PitRecord { photos: Default::default(), ..p.clone() };
    assert_eq!(out, Some(scouting_core::codec::Scanned::Pit(expected)));
    let one = scouting_core::codec::encode_pit_qr(&PitRecord { team_number: Some(1), ..pit() }, DEFAULT_QR_MAX).unwrap();
    assert!(QrAssembler::new().add(&one[0]).is_err());
}

#[test]
fn a_newer_pit_from_a_qr_keeps_the_photos_we_already_had() {
    let mut mine = PitRecord { team_number: Some(2694), photo_files: vec!["a.jpg".into()], updated_at: "2026-12-19T09:00:00Z".into(), ..pit() };
    mine.photos.insert("a.jpg".into(), "data:image/jpeg;base64,AAAA".into());
    let incoming = PitRecord { notes: "nuevo".into(), updated_at: "2026-12-19T10:00:00Z".into(), photos: Default::default(), ..mine.clone() };
    let m = merge_pits(&[mine.clone()], &[incoming]);
    assert_eq!(m.updated, 1);
    assert_eq!(m.records[0].notes, "nuevo");
    assert_eq!(m.records[0].photos, mine.photos);
}
