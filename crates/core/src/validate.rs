//! Required-field checks, driven by `esquema.json`.

use serde_json::Value;

use crate::records::{is_tile, MatchRecord, RobotStatus};
use crate::schema::{schema, Field};

/// Fields that still matter when the robot did not show up.
const NO_SHOW_REQUIRED: [&str; 6] = ["event_code", "match_label", "alliance", "team_number", "scout_name", "robot_status"];

fn is_set(field: &Field, value: &Value) -> bool {
    if value.is_null() {
        return false;
    }
    match field.kind.as_str() {
        "string" | "text" => value.as_str().is_some_and(|s| !s.trim().is_empty()),
        "tile" => value.as_str().is_some_and(is_tile),
        "int_range" => value.as_f64().is_some_and(|n| {
            n >= field.min.unwrap_or(f64::NEG_INFINITY) && n <= field.max.unwrap_or(f64::INFINITY)
        }),
        "int" => value.as_f64().is_some_and(|n| n.is_finite() && n > 0.0),
        "enum" => value.as_str().is_some_and(|s| field.values.iter().any(|v| v == s)),
        _ => true,
    }
}

/// Spanish labels of required fields that are still missing, in schema order.
pub fn missing_required(r: &MatchRecord) -> Vec<String> {
    let no_show = r.robot_status == Some(RobotStatus::NoShow);
    let json = serde_json::to_value(r).expect("record serializes");
    schema()
        .match_fields
        .iter()
        .filter(|f| f.required && f.paper)
        .filter(|f| !no_show || NO_SHOW_REQUIRED.contains(&f.key.as_str()))
        .filter(|f| !is_set(f, json.get(&f.key).unwrap_or(&Value::Null)))
        .map(|f| f.label.clone())
        .collect()
}

pub fn is_complete(r: &MatchRecord) -> bool {
    missing_required(r).is_empty()
}
