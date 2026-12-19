//! App-wide reactive state and the actions that touch storage or the network.

use leptos::prelude::*;
use scouting_core::codec::{merge_matches, merge_pits};
use scouting_core::ftcscout::{EventData, Source};
use scouting_core::schema::schema;
use scouting_core::{MatchRecord, PitRecord};
use serde::{Deserialize, Serialize};

use crate::sync::{self, SyncStatus};
use crate::{browser, db, net};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub scout_name: String,
    pub team_number: u32,
    pub event_code: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { scout_name: String::new(), team_number: schema().default_team, event_code: schema().default_event.clone() }
    }
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub settings: RwSignal<Settings>,
    pub records: RwSignal<Vec<MatchRecord>>,
    pub pits: RwSignal<Vec<PitRecord>>,
    pub event: RwSignal<Option<EventData>>,
    pub unexported: RwSignal<usize>,
    pub online: RwSignal<bool>,
    pub sync: RwSignal<SyncStatus>,
    /// Sync server URL and team key, loaded at start.
    pub sync_cfg: RwSignal<(String, String)>,
    /// Bumps when board ops or picklists arrive from other devices.
    pub remote_rev: RwSignal<u32>,
    /// A match another view asked to open in the board (the shell switches tab).
    pub open_board: RwSignal<Option<String>>,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            settings: RwSignal::new(Settings::default()),
            records: RwSignal::new(vec![]),
            pits: RwSignal::new(vec![]),
            event: RwSignal::new(None),
            unexported: RwSignal::new(0),
            online: RwSignal::new(browser::online()),
            sync: RwSignal::new(SyncStatus::Off),
            sync_cfg: RwSignal::new((String::new(), String::new())),
            remote_rev: RwSignal::new(0),
            open_board: RwSignal::new(None),
        }
    }
}

pub fn state() -> AppState {
    expect_context::<AppState>()
}

pub async fn reload(s: AppState) {
    let matches = db::list_matches().await.unwrap_or_default();
    let n = db::unexported_count(&matches).await;
    s.records.set(matches);
    s.pits.set(db::list_pits().await.unwrap_or_default());
    s.unexported.set(n);
}

pub async fn load_settings(s: AppState) {
    let d = Settings::default();
    let settings = Settings {
        scout_name: db::get_setting("scoutName").await.unwrap_or(d.scout_name),
        team_number: db::get_setting("teamNumber").await.unwrap_or(d.team_number),
        event_code: db::get_setting("eventCode").await.unwrap_or(d.event_code),
    };
    s.settings.set(settings);
}

pub async fn save_settings(s: AppState, next: Settings) {
    let _ = db::set_setting("scoutName", &next.scout_name).await;
    let _ = db::set_setting("teamNumber", &next.team_number).await;
    let _ = db::set_setting("eventCode", &next.event_code).await;
    let changed = next.event_code != s.settings.get_untracked().event_code;
    s.settings.set(next.clone());
    if changed {
        let ev = match db::get_event(&next.event_code).await {
            Some(ev) => Some(ev),
            None => net::load_snapshot(&next.event_code).await,
        };
        s.event.set(ev);
        leptos::task::spawn_local(async move {
            refresh_event(s, next.event_code).await;
        });
    }
}

/// Event data at start: last saved copy, else the bundled snapshot.
pub async fn load_initial_event(s: AppState, code: &str) {
    let ev = match db::get_event(code).await {
        Some(ev) => Some(EventData { source: Source::Cache, ..ev }),
        None => net::load_snapshot(code).await,
    };
    s.event.set(ev);
}

/// Live refresh from FTCScout. Returns the message for the user.
pub async fn refresh_event(s: AppState, code: String) -> String {
    match net::fetch_event(&code, schema().season).await {
        Ok(mut live) => {
            // A refresh where some team calls failed keeps what the last copy and the snapshot knew.
            let prev = match s.event.get_untracked().filter(|e| e.code == code) {
                Some(e) => Some(e),
                None => db::get_event(&code).await,
            };
            if let Some(prev) = prev {
                scouting_core::ftcscout::keep_known(&mut live, &prev);
            }
            if let Some(snap) = net::load_snapshot(&code).await {
                scouting_core::ftcscout::keep_known(&mut live, &snap);
            }
            let _ = db::put_event(&live).await;
            let msg = format!("FTCScout actualizado: {} equipos, {} matches.", live.teams.len(), live.matches.len());
            s.event.set(Some(live));
            msg
        }
        Err(err) => {
            if s.event.get_untracked().is_none_or(|e| e.code != code) {
                let cached = match db::get_event(&code).await {
                    Some(ev) => Some(EventData { source: if ev.source == Source::Live { Source::Cache } else { ev.source }, ..ev }),
                    None => net::load_snapshot(&code).await,
                };
                s.event.set(cached);
            }
            format!("No se pudo actualizar ({err}). Se usa la última copia.")
        }
    }
}

pub async fn save_match(s: AppState, r: &MatchRecord) {
    let _ = db::put_match(r).await;
    reload(s).await;
    sync::enqueue(s, sync::match_change(r)).await;
}

pub async fn save_pit(s: AppState, p: &PitRecord) {
    let _ = db::put_pit(p).await;
    reload(s).await;
    sync::enqueue(s, sync::pit_change(p)).await;
}

/// Merges records from another device. Returns the message for the user.
pub async fn import(s: AppState, in_matches: Vec<MatchRecord>, in_pits: Vec<PitRecord>) -> String {
    let m = merge_matches(&s.records.get_untracked(), &in_matches);
    let p = merge_pits(&s.pits.get_untracked(), &in_pits);
    for r in &m.records {
        if in_matches.iter().any(|x| x.record_id == r.record_id) {
            let _ = db::put_match(r).await;
            sync::enqueue(s, sync::match_change(r)).await;
        }
    }
    for r in &p.records {
        let _ = db::put_pit(r).await;
        if in_pits.iter().any(|x| x.key() == r.key()) {
            sync::enqueue(s, sync::pit_change(r)).await;
        }
    }
    // Imported records came from another device: they are already exported there.
    let ids: Vec<String> = in_matches.iter().map(|r| r.record_id.clone()).collect();
    let _ = db::mark_exported(&ids, &browser::iso_now()).await;
    reload(s).await;
    format!(
        "Importados: {} nuevos, {} actualizados, {} sin cambio (match); {} de pit.",
        m.added,
        m.updated,
        m.unchanged,
        p.added + p.updated
    )
}

pub async fn mark_exported(s: AppState, ids: Vec<String>) {
    let _ = db::mark_exported(&ids, &browser::iso_now()).await;
    reload(s).await;
}
