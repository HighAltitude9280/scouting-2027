//! The QR codes the app draws are readable by the decoder the app's scanner uses (rqrr),
//! including multi-part records. Rendered as pixels with the same code and EC level M.

mod common;
use qrcode::{EcLevel, QrCode};
use scouting_core::codec::{encode_record_qr, QrAssembler, DEFAULT_QR_MAX};
use scouting_core::records::{Alliance, Piece, Shot, ShotPhase};
use scouting_core::MatchRecord;

fn scan(payload: &str) -> String {
    let code = QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::M).unwrap();
    let img = code.render::<image::Luma<u8>>().min_dimensions(520, 520).build();
    let mut prepared = rqrr::PreparedImage::prepare(img);
    let grids = prepared.detect_grids();
    assert_eq!(grids.len(), 1, "one QR in the image");
    grids[0].decode().expect("decodes").1
}

fn heavy() -> MatchRecord {
    let shots = (0..60)
        .map(|i| Shot { t: 1_797_604_800_000.0 + f64::from(i) * 1700.0, phase: if i < 8 { ShotPhase::Auto } else { ShotPhase::Teleop }, made: i % 3 != 0, piece: (i % 3 != 0).then_some(Piece::Pollen) })
        .collect();
    MatchRecord {
        match_label: "Q27".into(),
        alliance: Some(Alliance::Blue),
        team_number: Some(24094),
        auto_start_tile: Some("C2".into()),
        shots,
        notes: "Defiende fuerte; se atoró en el muro dos veces. ".repeat(6),
        ..common::base("b1c2d3e4-0000-4000-8000-000000000001")
    }
}

#[test]
fn a_heavy_record_scans_back_losslessly() {
    let r = heavy();
    let mut asm = QrAssembler::new();
    let mut out = None;
    for p in encode_record_qr(&r, DEFAULT_QR_MAX).unwrap().iter().rev() {
        let read = scan(p);
        assert_eq!(&read, p);
        out = asm.add(&read).unwrap().or(out);
    }
    assert_eq!(out, Some(r));
}

#[test]
fn a_forced_multi_part_split_also_scans_and_reassembles() {
    let r = heavy();
    let parts = encode_record_qr(&r, 200).unwrap();
    assert!(parts.len() > 1);
    let mut asm = QrAssembler::new();
    let mut out = None;
    for p in &parts {
        out = asm.add(&scan(p)).unwrap().or(out);
    }
    assert_eq!(out, Some(r));
}

#[test]
fn the_svg_data_url_is_an_image() {
    let url = scouting_core::qr::qr_data_url("HA1|x|1|1|abc", 520).unwrap();
    assert!(url.starts_with("data:image/svg+xml;utf8,%3C"));
    assert!(!url.contains('#') && !url.contains('"'));
}
