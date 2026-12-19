//! FTCScout REST v1 data, parsed into what the app shows. Fetching lives in the web crate;
//! this module only parses JSON, so it is tested with real captured responses.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const API: &str = "https://api.ftcscout.org/rest/v1/";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Opr {
    pub tot: f64,
    pub auto: f64,
    pub dc: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonOpr {
    pub tot: f64,
    pub auto: f64,
    pub dc: f64,
    pub eg: f64,
    pub world_rank: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventTeam {
    pub team_number: u32,
    pub name: String,
    pub event_opr: Option<Opr>,
    pub season_opr: Option<SeasonOpr>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventMatch {
    pub label: String,
    pub level: String,
    pub order: u32,
    pub scheduled_start_time: Option<String>,
    pub played: bool,
    pub red: Vec<u32>,
    pub blue: Vec<u32>,
    pub red_score: Option<f64>,
    pub blue_score: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Live,
    Snapshot,
    Cache,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventData {
    pub code: String,
    pub name: String,
    pub fetched_at: String,
    pub source: Source,
    pub teams: Vec<EventTeam>,
    pub matches: Vec<EventMatch>,
}

fn u(v: &Value) -> u32 {
    v.as_u64().unwrap_or(0) as u32
}

pub fn match_label(level: &str, id: u32, series: u32) -> String {
    if level == "Quals" {
        format!("Q{id}")
    } else {
        format!("P{series}")
    }
}

pub fn parse_matches(raw: &[Value]) -> Vec<EventMatch> {
    let mut out: Vec<EventMatch> = raw
        .iter()
        .map(|m| {
            let level = m["tournamentLevel"].as_str().unwrap_or("").to_string();
            let (id, series) = (u(&m["id"]), u(&m["series"]));
            let side = |a: &str| {
                let mut ts: Vec<&Value> = m["teams"].as_array().map(|x| x.iter().filter(|t| t["alliance"] == a).collect()).unwrap_or_default();
                ts.sort_by_key(|t| t["station"].as_str().unwrap_or("").to_string());
                ts.iter().map(|t| u(&t["teamNumber"])).collect::<Vec<_>>()
            };
            EventMatch {
                label: match_label(&level, id, series),
                order: if level == "Quals" { id } else { 100_000 + series },
                level,
                scheduled_start_time: m["scheduledStartTime"].as_str().map(String::from),
                played: m["hasBeenPlayed"].as_bool().unwrap_or(false),
                red: side("Red"),
                blue: side("Blue"),
                red_score: m["scores"]["red"]["totalPoints"].as_f64(),
                blue_score: m["scores"]["blue"]["totalPoints"].as_f64(),
            }
        })
        .collect();
    out.sort_by_key(|m| m.order);
    out
}

pub fn event_opr(stats: &Value) -> Option<Opr> {
    let o = stats.get("opr")?;
    if o.is_null() {
        return None;
    }
    Some(Opr { tot: o["totalPointsNp"].as_f64()?, auto: o["autoPoints"].as_f64().unwrap_or(0.0), dc: o["dcPoints"].as_f64().unwrap_or(0.0) })
}

pub fn season_opr(qs: &Value) -> Option<SeasonOpr> {
    let tot = qs.get("tot")?;
    Some(SeasonOpr {
        tot: tot["value"].as_f64()?,
        auto: qs["auto"]["value"].as_f64().unwrap_or(0.0),
        dc: qs["dc"]["value"].as_f64().unwrap_or(0.0),
        eg: qs["eg"]["value"].as_f64().unwrap_or(0.0),
        world_rank: tot["rank"].as_u64().map(|r| r as u32),
    })
}

/// Parses the snapshot bundled at build time (`public/snapshot/<EVENT>.json`).
pub fn parse_snapshot(s: &Value) -> EventData {
    EventData {
        code: s["event"]["code"].as_str().unwrap_or("").to_string(),
        name: s["event"]["name"].as_str().unwrap_or("").to_string(),
        fetched_at: s["fetchedAt"].as_str().unwrap_or("").to_string(),
        source: Source::Snapshot,
        teams: s["teams"]
            .as_array()
            .map(|ts| {
                ts.iter()
                    .map(|t| EventTeam {
                        team_number: u(&t["teamNumber"]),
                        name: t["name"].as_str().unwrap_or("").to_string(),
                        event_opr: event_opr(&t["stats"]),
                        season_opr: season_opr(&t["quickStats"]),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        matches: parse_matches(s["matches"].as_array().map(Vec::as_slice).unwrap_or(&[])),
    }
}

/// Builds the event from live API responses (already fetched). `teams` pairs each event team
/// entry with its `teams/<n>` info and `quick-stats` (either may be missing: a 404).
/// Fills what a live refresh lost (a team whose `teams/<n>` or quick-stats call failed, e.g. a 429)
/// from an older copy of the same event, so a partial refresh never blanks names or season OPR.
pub fn keep_known(live: &mut EventData, prev: &EventData) {
    for t in &mut live.teams {
        let Some(old) = prev.teams.iter().find(|o| o.team_number == t.team_number) else { continue };
        if t.name.is_empty() {
            t.name.clone_from(&old.name);
        }
        if t.season_opr.is_none() {
            t.season_opr = old.season_opr;
        }
    }
}

pub fn build_live_event(code: &str, ev: &Value, teams: &[(Value, Option<Value>, Option<Value>)], matches: &[Value], now: &str) -> EventData {
    let mut list: Vec<EventTeam> = teams
        .iter()
        .map(|(t, info, qs)| EventTeam {
            team_number: u(&t["teamNumber"]),
            name: info.as_ref().and_then(|i| i["name"].as_str()).unwrap_or("").to_string(),
            event_opr: event_opr(&t["stats"]),
            season_opr: qs.as_ref().and_then(season_opr),
        })
        .collect();
    list.sort_by_key(|t| t.team_number);
    EventData {
        code: code.to_string(),
        name: ev["name"].as_str().unwrap_or(code).to_string(),
        fetched_at: now.to_string(),
        source: Source::Live,
        teams: list,
        matches: parse_matches(matches),
    }
}
