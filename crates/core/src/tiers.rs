//! Tier S/A/B/C of each team in an event, for the analysis table and the picklist.
//!
//! Score: our EPA when we scouted the team at least twice, else its season OPR
//! [inferido: both are points per robot, so they share one scale]. Tier by place
//! among the teams with a score: top 10 % S, to 35 % A, to 70 % B, the rest C.

use crate::analysis::TeamSummary;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tier {
    S,
    A,
    B,
    C,
}

impl Tier {
    pub fn letter(self) -> &'static str {
        match self {
            Tier::S => "S",
            Tier::A => "A",
            Tier::B => "B",
            Tier::C => "C",
        }
    }
}

/// Scouted matches needed before our EPA replaces the season OPR.
pub const MIN_SCOUTED: usize = 2;

pub fn tier_score(s: &TeamSummary) -> Option<f64> {
    if s.scouted >= MIN_SCOUTED {
        s.epa
    } else {
        s.season_opr.map(|o| o.tot)
    }
}

/// (team, tier, score) for every team with a score, best first.
pub fn tiers(summaries: &[TeamSummary]) -> Vec<(u32, Tier, f64)> {
    let mut v: Vec<(u32, f64)> = summaries.iter().filter_map(|s| tier_score(s).map(|x| (s.team_number, x))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let n = v.len() as f64;
    v.into_iter()
        .enumerate()
        .map(|(i, (t, x))| {
            let p = i as f64 / n;
            let tier = if p < 0.10 { Tier::S } else if p < 0.35 { Tier::A } else if p < 0.70 { Tier::B } else { Tier::C };
            (t, tier, x)
        })
        .collect()
}
