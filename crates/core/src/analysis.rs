//! Basic analysis: one row per team (FTCScout + our scouting) and the next match of a team.

use serde::{Deserialize, Serialize};

use crate::ftcscout::{EventData, Opr, SeasonOpr};
use crate::records::{Alliance, MatchRecord, RobotStatus};
use crate::score::robot_points;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamSummary {
    pub team_number: u32,
    pub name: String,
    pub event_opr: Option<Opr>,
    pub season_opr: Option<SeasonOpr>,
    pub scouted: usize,
    pub epa: Option<f64>,
    pub floor: Option<f64>,
    pub ceiling: Option<f64>,
    pub auto_epa: Option<f64>,
    /// Made / attempted, AUTO + TELEOP.
    pub accuracy: Option<f64>,
    /// Seconds.
    pub cycle_median: Option<f64>,
    /// Share of scouted matches at 100 %.
    pub reliability: Option<f64>,
}

fn mean(xs: &[f64]) -> Option<f64> {
    (!xs.is_empty()).then(|| xs.iter().sum::<f64>() / xs.len() as f64)
}

fn median(xs: &[f64]) -> Option<f64> {
    if xs.is_empty() {
        return None;
    }
    let mut s = xs.to_vec();
    s.sort_by(f64::total_cmp);
    let m = s.len() / 2;
    Some(if s.len() % 2 == 1 { s[m] } else { (s[m - 1] + s[m]) / 2.0 })
}

/// One row per event team (plus scouted teams not on the list), in event order.
pub fn team_summaries(records: &[MatchRecord], event: &EventData) -> Vec<TeamSummary> {
    let mine: Vec<&MatchRecord> = records.iter().filter(|r| r.event_code == event.code && r.team_number.is_some()).collect();
    let mut numbers: Vec<u32> = event.teams.iter().map(|t| t.team_number).collect();
    for r in &mine {
        let n = r.team_number.unwrap();
        if !numbers.contains(&n) {
            numbers.push(n);
        }
    }
    numbers
        .into_iter()
        .map(|team_number| {
            let t = event.teams.iter().find(|x| x.team_number == team_number);
            let rs: Vec<&&MatchRecord> = mine.iter().filter(|r| r.team_number == Some(team_number)).collect();
            let pts: Vec<_> = rs.iter().map(|r| robot_points(r)).collect();
            let totals: Vec<f64> = pts.iter().map(|p| p.total).collect();
            let attempts: u32 = rs.iter().map(|r| r.auto_shots_attempted + r.teleop_shots_attempted).sum();
            let made: u32 = rs.iter().map(|r| r.auto_pollen_in_cell + r.auto_nectar_in_cell + r.teleop_pollen_in_cell + r.teleop_nectar_in_cell).sum();
            let cycles: Vec<f64> = rs.iter().flat_map(|r| r.teleop_cycle_times_s.iter().copied()).collect();
            TeamSummary {
                team_number,
                name: t.map(|t| t.name.clone()).unwrap_or_default(),
                event_opr: t.and_then(|t| t.event_opr),
                season_opr: t.and_then(|t| t.season_opr),
                scouted: rs.len(),
                epa: mean(&totals),
                floor: totals.iter().copied().reduce(f64::min),
                ceiling: totals.iter().copied().reduce(f64::max),
                auto_epa: mean(&pts.iter().map(|p| p.auto).collect::<Vec<_>>()),
                accuracy: (attempts > 0).then(|| f64::from(made) / f64::from(attempts)),
                cycle_median: median(&cycles),
                reliability: (!rs.is_empty()).then(|| {
                    rs.iter().filter(|r| r.robot_status == Some(RobotStatus::Operational)).count() as f64 / rs.len() as f64
                }),
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NextMatch {
    pub label: String,
    pub scheduled_start_time: Option<String>,
    pub alliance: Alliance,
    pub partners: Vec<u32>,
    pub rivals: Vec<u32>,
}

/// First unplayed match of a team in the schedule.
pub fn next_match_for(team_number: u32, event: &EventData) -> Option<NextMatch> {
    event.matches.iter().filter(|m| !m.played).find_map(|m| {
        let alliance = if m.red.contains(&team_number) {
            Alliance::Red
        } else if m.blue.contains(&team_number) {
            Alliance::Blue
        } else {
            return None;
        };
        let (own, other) = if alliance == Alliance::Red { (&m.red, &m.blue) } else { (&m.blue, &m.red) };
        Some(NextMatch {
            label: m.label.clone(),
            scheduled_start_time: m.scheduled_start_time.clone(),
            alliance,
            partners: own.iter().copied().filter(|&n| n != team_number).collect(),
            rivals: other.clone(),
        })
    })
}
