//! Points per robot, from Competition Manual TU13, Table 10-2 (via `esquema.json`).

use crate::records::{FlowerOwned, MatchRecord, RobotStatus};
use crate::schema::{schema, Points};

pub fn points() -> &'static Points {
    &schema().points
}

/// Share of one TIP credited to each ball the robot put in the CELL (decision 12 of the plan).
pub fn points_per_cell_ball() -> f64 {
    let p = points();
    p.hive_tip / p.balls_per_tip_assumed
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PhasePoints {
    pub auto: f64,
    pub teleop: f64,
    pub endgame: f64,
    pub total: f64,
}

fn yes(b: Option<bool>) -> f64 {
    if b == Some(true) {
        1.0
    } else {
        0.0
    }
}

/// Estimated points this robot contributed in one match.
pub fn robot_points(r: &MatchRecord) -> PhasePoints {
    if r.robot_status == Some(RobotStatus::NoShow) {
        return PhasePoints::default();
    }
    let p = points();
    let cell = points_per_cell_ball();
    let auto = p.leave_auto * yes(r.auto_leave)
        + p.park_auto * yes(r.auto_park)
        + cell * f64::from(r.auto_pollen_in_cell + r.auto_nectar_in_cell);
    let teleop = cell * f64::from(r.teleop_pollen_in_cell + r.teleop_nectar_in_cell)
        + p.ball_in_garden * f64::from(r.teleop_garden_balls);
    let flower_balls = if r.end_flower_owned == Some(FlowerOwned::Yes) {
        f64::from(r.end_flower_pollen + r.end_flower_nectar)
    } else {
        0.0
    };
    let endgame = p.park_teleop * yes(r.end_park)
        + p.ball_in_owned_flower * flower_balls
        + p.bottom_nectar_bonus * yes(r.end_bottom_nectar_bonus);
    PhasePoints { auto, teleop, endgame, total: auto + teleop + endgame }
}
