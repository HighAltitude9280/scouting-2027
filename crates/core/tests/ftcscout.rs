use scouting_core::ftcscout::{build_live_event, keep_known, match_label, parse_matches, parse_snapshot, Source};
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../tests/fixtures/mxguq.json")).unwrap()
}
fn snapshot() -> Value {
    serde_json::from_str(include_str!("../../../public/snapshot/MXTOQ.json")).unwrap()
}

#[test]
fn quals_are_q_id_and_playoffs_are_p_series() {
    assert_eq!(match_label("Quals", 12, 0), "Q12");
    assert_eq!(match_label("DoubleElim", 24001, 4), "P4");
}

#[test]
fn parse_matches_keeps_every_real_mxguq_match_ordered_with_both_alliances() {
    let f = fixture();
    let ms = parse_matches(f["matches"].as_array().unwrap());
    assert_eq!(ms.len(), 39);
    assert_eq!((ms[0].label.as_str(), ms[0].played, ms[0].red.clone()), ("Q1", true, vec![22372, 24883]));
    assert_eq!(ms[0].blue.len(), 2);
    assert_eq!(ms.last().unwrap().label, "P10");
    assert_eq!(ms[0].red_score, Some(41.0));
}

#[test]
fn snapshot_has_the_19_mxtoq_teams_with_names_26333_included() {
    let ev = parse_snapshot(&snapshot());
    assert_eq!(ev.teams.len(), 19);
    assert_eq!(ev.teams.iter().find(|t| t.team_number == 26333).unwrap().name, "PrepaTec - Low Altitude Robotics");
    assert_eq!(ev.source, Source::Snapshot);
}

#[test]
fn snapshot_keeps_season_opr_where_ftcscout_has_it() {
    let ev = parse_snapshot(&snapshot());
    let tot = ev.teams.iter().find(|t| t.team_number == 24094).unwrap().season_opr.unwrap().tot;
    assert!((tot - 40.8).abs() < 0.05);
    assert!(ev.teams.iter().find(|t| t.team_number == 8327).unwrap().season_opr.is_none());
}

#[test]
fn builds_the_live_event_from_api_responses() {
    let f = fixture();
    let teams: Vec<_> = f["teams"].as_array().unwrap()[..2]
        .iter()
        .map(|t| {
            let n = t["teamNumber"].as_u64().unwrap();
            (t.clone(), Some(json!({ "name": format!("Team {n}") })), Some(json!({ "tot": {"value": 50, "rank": 10}, "auto": {"value": 10}, "dc": {"value": 30}, "eg": {"value": 10} })))
        })
        .collect();
    let ev = build_live_event("MXGUQ", &json!({"code": "MXGUQ", "name": "Regional Jalisco"}), &teams, &f["matches"].as_array().unwrap()[..1], "now");
    assert_eq!(ev.source, Source::Live);
    assert_eq!(ev.name, "Regional Jalisco");
    assert_eq!(ev.teams[0].name, "Team 13531");
    assert_eq!(ev.teams[0].season_opr.unwrap().tot, 50.0);
    assert_eq!(ev.teams[0].season_opr.unwrap().world_rank, Some(10));
    assert!(ev.teams[0].event_opr.unwrap().tot > 0.0);
    assert_eq!(ev.matches.len(), 1);
}

#[test]
fn a_team_without_season_stats_gets_none() {
    let ev = build_live_event("X", &json!({"code": "X", "name": "X"}), &[(json!({"teamNumber": 1, "stats": null}), Some(json!({"name": "Uno"})), None)], &[], "now");
    assert_eq!(ev.teams[0].name, "Uno");
    assert!(ev.teams[0].event_opr.is_none() && ev.teams[0].season_opr.is_none());
}

#[test]
fn a_refresh_that_lost_a_team_keeps_its_name_and_season_opr_from_the_previous_copy() {
    let prev = parse_snapshot(&snapshot());
    let known = prev.teams.iter().find(|t| t.team_number == 24094).unwrap().clone();
    assert!(!known.name.is_empty() && known.season_opr.is_some());
    // FTCScout answered the event but not teams/24094 nor its quick-stats (e.g. a 429).
    let teams: Vec<(Value, Option<Value>, Option<Value>)> = vec![
        (json!({ "teamNumber": 24094, "stats": null }), None, None),
        (json!({ "teamNumber": 26333, "stats": null }), Some(json!({ "name": "Nuevo nombre" })), None),
    ];
    let mut live = build_live_event("MXTOQ", &json!({ "name": "Toluca" }), &teams, &[], "2026-12-19T15:00:00Z");
    keep_known(&mut live, &prev);
    let t = live.teams.iter().find(|t| t.team_number == 24094).unwrap();
    assert_eq!(t.name, known.name);
    assert_eq!(t.season_opr, known.season_opr);
    // What FTCScout did send wins over the old copy.
    assert_eq!(live.teams.iter().find(|t| t.team_number == 26333).unwrap().name, "Nuevo nombre");
    assert_eq!(live.source, Source::Live);
}
