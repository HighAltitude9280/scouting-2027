#![allow(dead_code)]
use scouting_core::records::{new_match_record, new_pit_record};
use scouting_core::{MatchRecord, PitRecord};

pub fn base(id: &str) -> MatchRecord {
    new_match_record("MXTOQ", "Ana", id.to_string(), 0.0)
}

pub fn pit() -> PitRecord {
    new_pit_record("MXTOQ", "Ana", 0.0)
}
