//! Record shapes. JSON keys mirror `esquema.json` and the TypeScript app, so files and QR codes
//! move between both apps unchanged.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::schema::schema_version;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Alliance {
    Red,
    Blue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RobotStatus {
    Operational,
    PartialFailure,
    Disconnected,
    NoShow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Card {
    None,
    Yellow,
    Red,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlowerOwned {
    Yes,
    No,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Piece {
    Pollen,
    Nectar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShotPhase {
    Auto,
    Teleop,
}

/// One launch toward the CELL, tapped live by the scout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shot {
    /// Milliseconds since epoch.
    pub t: f64,
    pub phase: ShotPhase,
    pub made: bool,
    /// `None` for a miss.
    pub piece: Option<Piece>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchRecord {
    pub schema_version: u32,
    pub record_id: String,
    pub event_code: String,
    pub match_label: String,
    pub alliance: Option<Alliance>,
    pub team_number: Option<u32>,
    pub scout_name: String,
    pub auto_start_tile: Option<String>,
    pub auto_leave: Option<bool>,
    pub auto_shots_attempted: u32,
    pub auto_pollen_in_cell: u32,
    pub auto_nectar_in_cell: u32,
    pub auto_tips_closed: u32,
    pub auto_park: Option<bool>,
    pub teleop_shots_attempted: u32,
    pub teleop_pollen_in_cell: u32,
    pub teleop_nectar_in_cell: u32,
    pub teleop_tips_closed: u32,
    pub teleop_tip_ball_counts: Vec<u32>,
    pub teleop_cycle_times_s: Vec<f64>,
    pub teleop_garden_balls: u32,
    pub teleop_defense: Option<bool>,
    pub end_flower_pollen: u32,
    pub end_flower_nectar: u32,
    pub end_flower_owned: Option<FlowerOwned>,
    pub end_bottom_nectar_bonus: Option<bool>,
    pub end_park: Option<bool>,
    pub robot_status: Option<RobotStatus>,
    pub minor_fouls: u32,
    pub major_fouls: u32,
    pub card: Option<Card>,
    pub driver_skill: Option<u32>,
    pub notes: String,
    // App-only fields (not in the CSV).
    #[serde(default)]
    pub shots: Vec<Shot>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PitRecord {
    pub schema_version: u32,
    pub event_code: String,
    pub team_number: Option<u32>,
    pub team_name: String,
    pub scout_name: String,
    pub drivetrain: Option<String>,
    pub weight_lb: Option<f64>,
    pub intake: Option<String>,
    pub capacity: Option<u32>,
    pub hive_mechanism: Option<String>,
    pub shooter_type: Option<String>,
    pub flower_mechanism: String,
    pub auto_routines: String,
    pub auto_preferred_tile: Option<String>,
    pub auto_points_estimate: Option<f64>,
    pub sensors: Vec<String>,
    pub preferred_role: Option<String>,
    pub driver_practice: Option<String>,
    pub notes: String,
    pub photo_files: Vec<String>,
    /// App-only: photos as data URLs, keyed by file name.
    #[serde(default)]
    pub photos: BTreeMap<String, String>,
    pub updated_at: String,
}

impl PitRecord {
    pub fn key(&self) -> String {
        pit_key(&self.event_code, self.team_number)
    }
}

pub fn pit_key(event_code: &str, team_number: Option<u32>) -> String {
    match team_number {
        Some(n) => format!("{event_code}-{n}"),
        None => format!("{event_code}-null"),
    }
}

/// ISO-8601 UTC timestamp (`2026-12-18T10:00:00.000Z`) from milliseconds since epoch.
pub fn iso_from_ms(ms: f64) -> String {
    let ms = ms.max(0.0) as i64;
    let secs = ms.div_euclid(1000);
    let milli = ms.rem_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    if mo <= 2 {
        y += 1;
    }
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}.{milli:03}Z")
}

pub fn new_match_record(event_code: &str, scout_name: &str, id: String, now_ms: f64) -> MatchRecord {
    let ts = iso_from_ms(now_ms);
    MatchRecord {
        schema_version: schema_version(),
        record_id: id,
        event_code: event_code.to_string(),
        match_label: String::new(),
        alliance: None,
        team_number: None,
        scout_name: scout_name.to_string(),
        auto_start_tile: None,
        auto_leave: None,
        auto_shots_attempted: 0,
        auto_pollen_in_cell: 0,
        auto_nectar_in_cell: 0,
        auto_tips_closed: 0,
        auto_park: None,
        teleop_shots_attempted: 0,
        teleop_pollen_in_cell: 0,
        teleop_nectar_in_cell: 0,
        teleop_tips_closed: 0,
        teleop_tip_ball_counts: vec![],
        teleop_cycle_times_s: vec![],
        teleop_garden_balls: 0,
        teleop_defense: None,
        end_flower_pollen: 0,
        end_flower_nectar: 0,
        end_flower_owned: None,
        end_bottom_nectar_bonus: None,
        end_park: None,
        robot_status: None,
        minor_fouls: 0,
        major_fouls: 0,
        card: None,
        driver_skill: None,
        notes: String::new(),
        shots: vec![],
        created_at: ts.clone(),
        updated_at: ts,
    }
}

pub fn new_pit_record(event_code: &str, scout_name: &str, now_ms: f64) -> PitRecord {
    PitRecord {
        schema_version: schema_version(),
        event_code: event_code.to_string(),
        team_number: None,
        team_name: String::new(),
        scout_name: scout_name.to_string(),
        drivetrain: None,
        weight_lb: None,
        intake: None,
        capacity: None,
        hive_mechanism: None,
        shooter_type: None,
        flower_mechanism: String::new(),
        auto_routines: String::new(),
        auto_preferred_tile: None,
        auto_points_estimate: None,
        sensors: vec![],
        preferred_role: None,
        driver_practice: None,
        notes: String::new(),
        photo_files: vec![],
        photos: BTreeMap::new(),
        updated_at: iso_from_ms(now_ms),
    }
}

/// A start tile is a column A–F and a row 1–6, e.g. `C2`.
pub fn is_tile(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 2 && (b'A'..=b'F').contains(&b[0]) && (b'1'..=b'6').contains(&b[1])
}
