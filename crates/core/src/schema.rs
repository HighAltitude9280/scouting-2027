//! The scouting schema (`esquema.json`), parsed once.

use serde::Deserialize;
use std::sync::OnceLock;

pub const SCHEMA_JSON: &str = include_str!("../esquema.json");

#[derive(Debug, Clone, Deserialize)]
pub struct Points {
    pub leave_auto: f64,
    pub park_auto: f64,
    pub park_teleop: f64,
    pub hive_tip: f64,
    pub ball_remaining_in_cell_teleop: f64,
    pub bottom_nectar_bonus: f64,
    pub ball_in_owned_flower: f64,
    pub ball_in_garden: f64,
    pub balls_per_tip_assumed: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Field {
    pub key: String,
    pub label: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default = "yes")]
    pub paper: bool,
    #[serde(default)]
    pub phase: Option<String>,
    #[serde(default)]
    pub values: Vec<String>,
    #[serde(default)]
    pub value_labels: Vec<String>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub help: Option<String>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
pub struct Schema {
    pub schema_version: u32,
    pub season: u32,
    pub default_team: u32,
    pub default_event: String,
    pub points: Points,
    #[serde(rename = "match")]
    pub match_fields: Vec<Field>,
    #[serde(rename = "pit")]
    pub pit_fields: Vec<Field>,
}

pub fn schema() -> &'static Schema {
    static S: OnceLock<Schema> = OnceLock::new();
    S.get_or_init(|| serde_json::from_str(SCHEMA_JSON).expect("esquema.json is valid"))
}

pub fn schema_version() -> u32 {
    schema().schema_version
}
