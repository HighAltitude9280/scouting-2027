mod common;
use common::base;
use scouting_core::records::{FlowerOwned, RobotStatus};
use scouting_core::score::{points, robot_points, PhasePoints};

#[test]
fn points_match_the_manual_tu13_table_10_2() {
    let p = points();
    assert_eq!(
        (p.leave_auto, p.park_auto, p.park_teleop, p.hive_tip, p.ball_remaining_in_cell_teleop),
        (3.0, 5.0, 5.0, 20.0, 2.0)
    );
    assert_eq!((p.bottom_nectar_bonus, p.ball_in_owned_flower, p.ball_in_garden, p.balls_per_tip_assumed), (5.0, 2.0, 1.0, 8.0));
}

#[test]
fn zero_for_an_empty_record() {
    assert_eq!(robot_points(&base("id")), PhasePoints::default());
}

#[test]
fn leave_is_3_and_auto_park_is_5() {
    let r = scouting_core::MatchRecord { auto_leave: Some(true), auto_park: Some(true), ..base("id") };
    assert_eq!(robot_points(&r).auto, 8.0);
}

#[test]
fn each_cell_ball_is_one_eighth_of_a_tip_in_auto_and_teleop() {
    let r = scouting_core::MatchRecord { auto_pollen_in_cell: 3, auto_nectar_in_cell: 1, teleop_pollen_in_cell: 8, ..base("id") };
    let p = robot_points(&r);
    assert_eq!((p.auto, p.teleop), (10.0, 20.0));
}

#[test]
fn garden_is_1_per_ball() {
    let r = scouting_core::MatchRecord { teleop_garden_balls: 4, ..base("id") };
    assert_eq!(robot_points(&r).teleop, 4.0);
}

#[test]
fn flower_balls_count_2_each_only_when_owned() {
    let r = scouting_core::MatchRecord { end_flower_pollen: 2, end_flower_nectar: 1, ..base("id") };
    let with = |o| robot_points(&scouting_core::MatchRecord { end_flower_owned: Some(o), ..r.clone() }).endgame;
    assert_eq!(with(FlowerOwned::Yes), 6.0);
    assert_eq!(with(FlowerOwned::No), 0.0);
    assert_eq!(with(FlowerOwned::Unknown), 0.0);
}

#[test]
fn final_park_is_5_and_bottom_nectar_bonus_is_5() {
    let r = scouting_core::MatchRecord { end_park: Some(true), end_bottom_nectar_bonus: Some(true), ..base("id") };
    assert_eq!(robot_points(&r).endgame, 10.0);
}

#[test]
fn total_is_the_sum_of_phases() {
    let r = scouting_core::MatchRecord { auto_leave: Some(true), teleop_pollen_in_cell: 4, end_park: Some(true), ..base("id") };
    assert_eq!(robot_points(&r), PhasePoints { auto: 3.0, teleop: 10.0, endgame: 5.0, total: 18.0 });
}

#[test]
fn a_no_show_scores_zero_even_with_stray_inputs() {
    let r = scouting_core::MatchRecord { robot_status: Some(RobotStatus::NoShow), auto_leave: Some(true), ..base("id") };
    assert_eq!(robot_points(&r).total, 0.0);
}
