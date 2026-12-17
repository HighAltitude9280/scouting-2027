mod common;
use scouting_core::analysis::{next_match_for, team_summaries};
use scouting_core::ftcscout::{EventData, EventMatch, EventTeam, SeasonOpr, Source};
use scouting_core::records::{new_match_record, Alliance, Card, RobotStatus};
use scouting_core::MatchRecord;
use std::cell::Cell;

thread_local!(static N: Cell<u32> = const { Cell::new(0) });

fn rec(team: u32) -> MatchRecord {
    let n = N.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    MatchRecord {
        match_label: format!("Q{n}"),
        alliance: Some(Alliance::Red),
        team_number: Some(team),
        auto_start_tile: Some("C1".into()),
        auto_leave: Some(true),
        robot_status: Some(RobotStatus::Operational),
        card: Some(Card::None),
        driver_skill: Some(3),
        ..new_match_record("MXTOQ", "Ana", format!("r{n}"), 0.0)
    }
}

fn m(label: &str, order: u32, played: bool, red: [u32; 2], blue: [u32; 2]) -> EventMatch {
    EventMatch { label: label.into(), level: "Quals".into(), order, scheduled_start_time: None, played, red: red.to_vec(), blue: blue.to_vec(), red_score: None, blue_score: None }
}

fn event() -> EventData {
    let team = |n: u32, name: &str, s: Option<SeasonOpr>| EventTeam { team_number: n, name: name.into(), event_opr: None, season_opr: s };
    EventData {
        code: "MXTOQ".into(),
        name: "Toluca".into(),
        fetched_at: "t".into(),
        source: Source::Snapshot,
        teams: vec![
            team(24094, "Bellum", Some(SeasonOpr { tot: 40.8, auto: 10.0, dc: 25.0, eg: 5.8, world_rank: Some(300) })),
            team(26333, "Low Altitude", Some(SeasonOpr { tot: 27.6, auto: 9.0, dc: 18.6, eg: 4.9, world_rank: Some(2593) })),
            team(8327, "Spartans", None),
        ],
        matches: vec![m("Q1", 1, true, [26333, 8327], [24094, 22572]), m("Q5", 5, false, [24094, 1], [26333, 2]), m("Q9", 9, false, [26333, 3], [4, 5])],
    }
}

fn close(a: Option<f64>, b: f64) -> bool {
    a.is_some_and(|a| (a - b).abs() < 1e-5)
}

#[test]
fn lists_every_event_team_with_ftcscout_numbers_even_when_not_scouted() {
    let rows = team_summaries(&[], &event());
    assert_eq!(rows.iter().map(|r| r.team_number).collect::<Vec<_>>(), [24094, 26333, 8327]);
    assert_eq!((rows[2].name.as_str(), rows[2].scouted, rows[2].epa, rows[2].season_opr), ("Spartans", 0, None, None));
}

#[test]
fn adds_scouted_teams_that_are_not_in_the_event_list() {
    assert!(team_summaries(&[rec(99999)], &event()).iter().any(|r| r.team_number == 99999));
}

#[test]
fn computes_epa_floor_ceiling_accuracy_median_cycle_and_reliability() {
    let records = [
        MatchRecord { teleop_shots_attempted: 10, teleop_pollen_in_cell: 8, teleop_cycle_times_s: vec![20.0, 30.0], ..rec(26333) }, // 3 + 20 = 23
        MatchRecord { auto_leave: Some(false), teleop_shots_attempted: 10, teleop_pollen_in_cell: 4, teleop_cycle_times_s: vec![25.0], robot_status: Some(RobotStatus::PartialFailure), ..rec(26333) }, // 10
        MatchRecord { robot_status: Some(RobotStatus::NoShow), auto_leave: None, ..rec(26333) }, // 0
    ];
    let rows = team_summaries(&records, &event());
    let row = rows.iter().find(|r| r.team_number == 26333).unwrap();
    assert_eq!(row.scouted, 3);
    assert!(close(row.epa, 11.0));
    assert_eq!((row.floor, row.ceiling), (Some(0.0), Some(23.0)));
    assert!(close(row.accuracy, 0.6));
    assert_eq!(row.cycle_median, Some(25.0));
    assert!(close(row.reliability, 1.0 / 3.0));
}

#[test]
fn ignores_records_from_other_events() {
    let r = MatchRecord { event_code: "MXGUQ".into(), ..rec(24094) };
    assert_eq!(team_summaries(&[r], &event()).iter().find(|x| x.team_number == 24094).unwrap().scouted, 0);
}

#[test]
fn accuracy_is_none_without_attempts() {
    let rows = team_summaries(&[rec(8327)], &event());
    assert_eq!(rows.iter().find(|r| r.team_number == 8327).unwrap().accuracy, None);
}

#[test]
fn next_match_is_the_first_unplayed_one_with_partners_and_rivals() {
    let n = next_match_for(26333, &event()).unwrap();
    assert_eq!((n.label.as_str(), n.alliance, n.partners, n.rivals), ("Q5", Alliance::Blue, vec![2], vec![24094, 1]));
}

#[test]
fn next_match_is_none_with_an_empty_schedule() {
    assert!(next_match_for(26333, &EventData { matches: vec![], ..event() }).is_none());
}
