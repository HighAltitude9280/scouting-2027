mod common;
use scouting_core::records::{Piece, Shot, ShotPhase};
use scouting_core::shots::{apply_shots, cycle_times, undo_last_shot, DEFAULT_BURST_GAP_MS};
use scouting_core::MatchRecord;

fn s(t: f64, made: bool, piece: Option<Piece>, phase: ShotPhase) -> Shot {
    Shot { t, phase, made, piece }
}
fn tele(t: f64, made: bool) -> Shot {
    s(t, made, made.then_some(Piece::Pollen), ShotPhase::Teleop)
}

#[test]
fn groups_shots_under_3s_into_one_burst_and_measures_burst_to_burst() {
    let shots = [tele(0.0, true), tele(500.0, true), tele(900.0, false), tele(20_000.0, true), tele(20_400.0, true), tele(41_500.0, true)];
    assert_eq!(cycle_times(&shots, DEFAULT_BURST_GAP_MS), [20.0, 21.5]);
}

#[test]
fn ignores_auto_shots_and_returns_nothing_for_a_single_burst() {
    let auto = [s(0.0, true, Some(Piece::Pollen), ShotPhase::Auto), s(10_000.0, true, Some(Piece::Pollen), ShotPhase::Auto)];
    assert!(cycle_times(&auto, DEFAULT_BURST_GAP_MS).is_empty());
    assert!(cycle_times(&[tele(0.0, true), tele(1000.0, true)], DEFAULT_BURST_GAP_MS).is_empty());
}

#[test]
fn sorts_by_time_before_grouping() {
    assert_eq!(cycle_times(&[tele(30_000.0, true), tele(0.0, true)], DEFAULT_BURST_GAP_MS), [30.0]);
}

#[test]
fn takes_a_configurable_burst_gap() {
    assert!(cycle_times(&[tele(0.0, true), tele(4000.0, true)], 5000.0).is_empty());
}

#[test]
fn apply_shots_derives_attempts_makes_per_phase_and_piece_and_cycles() {
    let shots = vec![
        s(0.0, true, Some(Piece::Pollen), ShotPhase::Auto),
        s(100.0, false, None, ShotPhase::Auto),
        s(200.0, true, Some(Piece::Nectar), ShotPhase::Auto),
        tele(40_000.0, true),
        tele(40_300.0, false),
        s(70_000.0, true, Some(Piece::Nectar), ShotPhase::Teleop),
    ];
    let r = apply_shots(&MatchRecord { shots, ..common::base("id") }, DEFAULT_BURST_GAP_MS);
    assert_eq!((r.auto_shots_attempted, r.auto_pollen_in_cell, r.auto_nectar_in_cell), (3, 1, 1));
    assert_eq!((r.teleop_shots_attempted, r.teleop_pollen_in_cell, r.teleop_nectar_in_cell), (3, 1, 1));
    assert_eq!(r.teleop_cycle_times_s, [30.0]);
}

#[test]
fn undo_removes_only_the_newest_shot_of_that_phase() {
    let a = s(0.0, true, Some(Piece::Pollen), ShotPhase::Auto);
    let shots = [a.clone(), tele(10.0, true), tele(20.0, false)];
    assert_eq!(undo_last_shot(&shots, ShotPhase::Teleop), [a.clone(), tele(10.0, true)]);
    assert_eq!(undo_last_shot(&shots, ShotPhase::Auto), [tele(10.0, true), tele(20.0, false)]);
    assert!(undo_last_shot(&[], ShotPhase::Auto).is_empty());
}
