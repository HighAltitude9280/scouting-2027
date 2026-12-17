mod common;
use scouting_core::csv::{matches_from_csv, matches_to_csv, pits_to_csv};
use scouting_core::records::{new_match_record, Alliance, Card, FlowerOwned, RobotStatus};
use scouting_core::schema::schema;
use scouting_core::MatchRecord;
use std::collections::HashMap;

fn rec() -> MatchRecord {
    MatchRecord {
        match_label: "Q7".into(),
        alliance: Some(Alliance::Red),
        team_number: Some(24094),
        auto_start_tile: Some("B1".into()),
        auto_leave: Some(true),
        teleop_pollen_in_cell: 6,
        teleop_tip_ball_counts: vec![8, 9],
        teleop_cycle_times_s: vec![21.5, 19.0],
        end_flower_owned: Some(FlowerOwned::Unknown),
        robot_status: Some(RobotStatus::PartialFailure),
        card: Some(Card::Yellow),
        driver_skill: Some(4),
        notes: "línea 1\nlínea 2".into(),
        ..new_match_record("MXTOQ", "Ana, \"la de pit\"", "r1".into(), 0.0)
    }
}

fn keys(fields: &[scouting_core::schema::Field]) -> String {
    fields.iter().map(|f| f.key.as_str()).collect::<Vec<_>>().join(",")
}

#[test]
fn header_is_exactly_the_schema_keys() {
    assert_eq!(matches_to_csv(&[]).split("\r\n").next().unwrap(), keys(&schema().match_fields));
    assert_eq!(pits_to_csv(&[]).split("\r\n").next().unwrap(), keys(&schema().pit_fields));
}

#[test]
fn round_trips_the_csv_fields_of_a_match_record() {
    let r = rec();
    let back = matches_from_csv(&matches_to_csv(std::slice::from_ref(&r)), || "new-id".into(), 0.0).unwrap().remove(0);
    // shots, created_at and updated_at are app-only.
    let expected = MatchRecord { shots: vec![], created_at: back.created_at.clone(), updated_at: back.updated_at.clone(), ..r };
    assert_eq!(back, expected);
    assert!(back.shots.is_empty());
}

#[test]
fn csv_cells_match_the_typescript_export() {
    // Numbers print like JavaScript's String(): 19, not 19.0.
    let line = matches_to_csv(&[rec()]);
    let row = line.split("\r\n").nth(1).unwrap();
    assert!(row.contains(",8;9,21.5;19,"), "{row}");
    assert!(row.contains("\"Ana, \"\"la de pit\"\"\""), "{row}");
}

#[test]
fn imports_a_hand_filled_paper_row() {
    let header: Vec<String> = schema().match_fields.iter().map(|f| f.key.clone()).collect();
    let mut row: HashMap<&str, &str> = header.iter().map(|k| (k.as_str(), "")).collect();
    for (k, v) in [
        ("event_code", "MXTOQ"), ("match_label", "Q2"), ("alliance", "blue"), ("team_number", "22572"), ("scout_name", "Luis"),
        ("auto_start_tile", "a6"), ("auto_leave", "1"), ("auto_pollen_in_cell", "3"), ("teleop_tip_ball_counts", "8; 8"),
        ("robot_status", "operational"), ("card", "none"), ("driver_skill", "5"),
    ] {
        row.insert(k, v);
    }
    let csv = format!("{}\n{}\n", header.join(","), header.iter().map(|k| row[k.as_str()]).collect::<Vec<_>>().join(","));
    let r = matches_from_csv(&csv, || "gen-1".into(), 0.0).unwrap().remove(0);
    assert_eq!(r.record_id, "gen-1");
    assert_eq!(r.schema_version, 1);
    assert_eq!(r.team_number, Some(22572));
    assert_eq!(r.auto_start_tile.as_deref(), Some("A6"));
    assert_eq!(r.auto_leave, Some(true));
    assert_eq!((r.auto_pollen_in_cell, r.auto_shots_attempted), (3, 0));
    assert_eq!(r.teleop_tip_ball_counts, [8, 8]);
    assert_eq!(r.driver_skill, Some(5));
    assert_eq!(r.auto_park, None);
    assert_eq!(r.end_flower_owned, None);
}

#[test]
fn rejects_a_csv_whose_header_is_not_ours() {
    let e = matches_from_csv("a,b\n1,2", || "x".into(), 0.0).unwrap_err();
    assert!(e.0.contains("encabezado"));
}
