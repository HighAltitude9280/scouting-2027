use scouting_core::sync::*;
use serde_json::json;

fn change(kind: Kind, key: &str, data: serde_json::Value) -> Change {
    Change { kind, key: key.into(), updated_at: "2026-12-18T10:00:00.000Z".into(), data }
}

#[test]
fn request_round_trips_as_json_with_snake_case_kinds() {
    let req = SyncRequest { cursor: 7, device: "d1".into(), changes: vec![change(Kind::BoardOp, "op1", json!({"board": "Q1"}))] };
    let text = serde_json::to_string(&req).unwrap();
    assert!(text.contains("\"kind\":\"board_op\""));
    let back: SyncRequest = serde_json::from_str(&text).unwrap();
    assert_eq!(back.changes, req.changes);
    assert_eq!(Kind::parse("picklist"), Some(Kind::Picklist));
    assert_eq!(Kind::parse("nope"), None);
}

#[test]
fn bad_changes_are_rejected_one_by_one_and_the_rest_pass() {
    let big = "x".repeat(MAX_DATA_BYTES + 10);
    let req = SyncRequest {
        cursor: 0,
        device: "d1".into(),
        changes: vec![
            change(Kind::Match, "ok", json!({"a": 1})),
            change(Kind::Match, "", json!({"a": 1})),
            change(Kind::Pit, "arr", json!([1, 2])),
            change(Kind::Pit, "big", json!({ "photo": big })),
        ],
    };
    let (ok, bad) = check_request(&req).unwrap();
    assert_eq!(ok.len(), 1);
    assert_eq!(bad.iter().map(|r| r.key.as_str()).collect::<Vec<_>>(), ["", "arr", "big"]);
}

#[test]
fn whole_request_fails_without_device_or_with_too_many_changes() {
    assert!(check_request(&SyncRequest::default()).is_err());
    let many = (0..=MAX_CHANGES).map(|i| change(Kind::Match, &i.to_string(), json!({}))).collect();
    assert!(check_request(&SyncRequest { cursor: 0, device: "d".into(), changes: many }).is_err());
    assert!(check_request(&SyncRequest { cursor: -1, device: "d".into(), changes: vec![] }).is_err());
}

#[test]
fn team_key_and_origin_checks() {
    assert!(key_matches("abc123", "abc123"));
    assert!(!key_matches("abc124", "abc123"));
    assert!(!key_matches("abc", "abc123"));
    assert!(!key_matches("", ""));
    assert!(origin_allowed("https://highaltitude9280.github.io"));
    assert!(origin_allowed("http://localhost:4173"));
    assert!(!origin_allowed("https://evil.example"));
    assert!(Kind::BoardOp.append_only() && !Kind::Match.append_only());
}
