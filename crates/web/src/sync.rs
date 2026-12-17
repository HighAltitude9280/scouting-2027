//! Offline-first sync with the team server (Cloudflare Worker + D1).
//!
//! Every local write goes to an outbox in IndexedDB first. A loop sends the
//! outbox when there is network and a team key, and applies what other
//! devices wrote. Lives in its own database so the v1 app never sees it.

use gloo_net::http::Request;
use leptos::prelude::*;
use rexie::{ObjectStore, Rexie, TransactionMode};
use scouting_core::codec::{merge_matches, merge_pits};
use scouting_core::sync::{Change, Kind, SyncRequest, SyncResponse, KEY_HEADER, MAX_CHANGES};
use scouting_core::{MatchRecord, PitRecord};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsValue;

use crate::browser::{self, from_js, to_js};
use crate::db;
use crate::state::{reload, AppState};

pub const DEFAULT_API: &str = "https://scouting-2027-api.scouting-2027-api.workers.dev";
const DB_NAME: &str = "scouting-2027-sync";
const PERIOD_MS: f64 = 10_000.0;

#[derive(Debug, Clone, PartialEq)]
pub enum SyncStatus {
    /// No team key yet: nothing leaves the device.
    Off,
    Pending(usize),
    Synced(String),
    Error(String),
}

impl SyncStatus {
    pub fn label(&self) -> String {
        match self {
            SyncStatus::Off => "Sin sincronizar (falta la clave)".into(),
            SyncStatus::Pending(n) => format!("Pendiente de sincronizar ({n})"),
            SyncStatus::Synced(at) => format!("Sincronizado {at}"),
            SyncStatus::Error(e) => format!("Error de sync: {e}"),
        }
    }
    pub fn class(&self) -> &'static str {
        match self {
            SyncStatus::Synced(_) => "sync ok",
            SyncStatus::Pending(_) => "sync warn",
            SyncStatus::Error(_) => "sync bad",
            SyncStatus::Off => "sync",
        }
    }
}

thread_local! {
    static DB: RefCell<Option<Rc<Rexie>>> = const { RefCell::new(None) };
    static KICK: Cell<bool> = const { Cell::new(false) };
    static RUNNING: Cell<bool> = const { Cell::new(false) };
}

type R<T> = Result<T, String>;

fn e(err: rexie::Error) -> String {
    format!("IndexedDB: {err}")
}

async fn open() -> R<Rc<Rexie>> {
    if let Some(db) = DB.with(|d| d.borrow().clone()) {
        return Ok(db);
    }
    let db = Rexie::builder(DB_NAME)
        .version(1)
        .add_object_store(ObjectStore::new("meta"))
        .add_object_store(ObjectStore::new("outbox"))
        // Rows of other kinds (board ops, picklists) as the server sent them.
        .add_object_store(ObjectStore::new("remote"))
        .build()
        .await
        .map_err(e)?;
    let db = Rc::new(db);
    DB.with(|d| *d.borrow_mut() = Some(db.clone()));
    Ok(db)
}

async fn put(store: &str, key: &str, value: &JsValue) -> R<()> {
    let db = open().await?;
    let tx = db.transaction(&[store], TransactionMode::ReadWrite).map_err(e)?;
    tx.store(store).map_err(e)?.put(value, Some(&JsValue::from_str(key))).await.map_err(e)?;
    tx.done().await.map(|_| ()).map_err(e)
}

async fn get(store: &str, key: &str) -> Option<JsValue> {
    let db = open().await.ok()?;
    let tx = db.transaction(&[store], TransactionMode::ReadOnly).ok()?;
    tx.store(store).ok()?.get(JsValue::from_str(key)).await.ok().flatten().filter(|v| !v.is_undefined())
}

async fn delete(store: &str, key: &str) -> R<()> {
    let db = open().await?;
    let tx = db.transaction(&[store], TransactionMode::ReadWrite).map_err(e)?;
    tx.store(store).map_err(e)?.delete(JsValue::from_str(key)).await.map_err(e)?;
    tx.done().await.map(|_| ()).map_err(e)
}

async fn all(store: &str) -> Vec<JsValue> {
    let Ok(db) = open().await else { return vec![] };
    let Ok(tx) = db.transaction(&[store], TransactionMode::ReadOnly) else { return vec![] };
    let Ok(st) = tx.store(store) else { return vec![] };
    st.get_all(None, None).await.unwrap_or_default()
}

async fn meta<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    get("meta", key).await.and_then(|v| from_js(&v))
}

async fn set_meta<T: serde::Serialize>(key: &str, v: &T) -> R<()> {
    put("meta", key, &to_js(v)).await
}

fn outbox_key(c: &Change) -> String {
    format!("{}:{}", c.kind.as_str(), c.key)
}

/// Server URL and team key as saved on this device.
pub async fn config() -> (String, String) {
    (meta("url").await.unwrap_or_else(|| DEFAULT_API.to_string()), meta("key").await.unwrap_or_default())
}

pub async fn device_id() -> String {
    if let Some(d) = meta::<String>("device").await {
        return d;
    }
    let d = browser::uuid();
    let _ = set_meta("device", &d).await;
    d
}

/// Queues a change for the server and wakes the loop.
pub async fn enqueue(s: AppState, change: Change) {
    let _ = put("outbox", &outbox_key(&change), &to_js(&change)).await;
    refresh_status(s).await;
    KICK.with(|k| k.set(true));
}

/// Saves a shared row made here (board op, picklist) and queues it.
pub async fn put_shared(s: AppState, change: Change) {
    let _ = put("remote", &outbox_key(&change), &to_js(&change)).await;
    enqueue(s, change).await;
}

/// Shared rows of one kind, as stored on this device (own and others').
pub async fn shared(kind: Kind) -> Vec<Change> {
    all("remote").await.iter().filter_map(from_js::<Change>).filter(|c| c.kind == kind).collect()
}

pub async fn shared_one(kind: Kind, key: &str) -> Option<Change> {
    get("remote", &format!("{}:{key}", kind.as_str())).await.and_then(|v| from_js(&v))
}

pub fn match_change(r: &MatchRecord) -> Change {
    Change { kind: Kind::Match, key: r.record_id.clone(), updated_at: r.updated_at.clone(), data: serde_json::to_value(r).unwrap_or_default() }
}

pub fn pit_change(p: &PitRecord) -> Change {
    Change { kind: Kind::Pit, key: p.key(), updated_at: p.updated_at.clone(), data: serde_json::to_value(p).unwrap_or_default() }
}

async fn outbox() -> Vec<Change> {
    all("outbox").await.iter().filter_map(from_js).collect()
}

async fn refresh_status(s: AppState) {
    let (_, key) = config().await;
    let n = all("outbox").await.len();
    if key.is_empty() {
        s.sync.set(SyncStatus::Off);
    } else if n > 0 {
        s.sync.set(SyncStatus::Pending(n));
    }
}

/// Saves the server settings. With a new key, queues everything on the device.
pub async fn save_config(s: AppState, url: String, key: String) -> String {
    let url = if url.trim().is_empty() { DEFAULT_API.to_string() } else { url.trim().trim_end_matches('/').to_string() };
    let (old_url, old_key) = config().await;
    let _ = set_meta("url", &url).await;
    let _ = set_meta("key", &key.trim().to_string()).await;
    s.sync_cfg.set((url.clone(), key.trim().to_string()));
    if url != old_url {
        let _ = set_meta("cursor", &0i64).await;
    }
    if !key.trim().is_empty() && (key.trim() != old_key || url != old_url) {
        for r in s.records.get_untracked() {
            let _ = put("outbox", &outbox_key(&match_change(&r)), &to_js(&match_change(&r))).await;
        }
        for p in s.pits.get_untracked() {
            let _ = put("outbox", &outbox_key(&pit_change(&p)), &to_js(&pit_change(&p))).await;
        }
    }
    refresh_status(s).await;
    KICK.with(|k| k.set(true));
    if key.trim().is_empty() { "Sin clave: los datos se quedan en este dispositivo.".into() } else { "Guardado. Sincronizando…".into() }
}

/// Starts the background loop once.
pub fn start(s: AppState) {
    if RUNNING.with(|r| r.replace(true)) {
        return;
    }
    leptos::task::spawn_local(async move {
        refresh_status(s).await;
        let mut last = f64::MIN;
        loop {
            let kicked = KICK.with(|k| k.replace(false));
            if kicked || browser::now_ms() - last >= PERIOD_MS {
                last = browser::now_ms();
                if browser::online() {
                    run(s).await;
                }
            }
            browser::sleep_ms(300).await;
        }
    });
}

async fn run(s: AppState) {
    let (url, key) = config().await;
    if key.is_empty() {
        s.sync.set(SyncStatus::Off);
        return;
    }
    let device = device_id().await;
    let mut applied = false;
    let mut rejected = Vec::new();
    for _round in 0..50 {
        let pending = outbox().await;
        let batch: Vec<Change> = pending.iter().take(MAX_CHANGES).cloned().collect();
        let cursor: i64 = meta("cursor").await.unwrap_or(0);
        let body = SyncRequest { cursor, device: device.clone(), changes: batch.clone() };
        let resp = match send(&url, &key, &body).await {
            Ok(r) => r,
            Err(err) => {
                s.sync.set(SyncStatus::Error(err));
                return;
            }
        };
        // Drop what the server took, unless it changed again meanwhile.
        for c in &batch {
            let k = outbox_key(c);
            let now: Option<Change> = get("outbox", &k).await.and_then(|v| from_js(&v));
            if now.is_some_and(|n| n.updated_at == c.updated_at) {
                let _ = delete("outbox", &k).await;
            }
        }
        rejected.extend(resp.rejected.iter().map(|r| format!("{} {}: {}", r.kind.as_str(), r.key, r.reason)));
        if !resp.changes.is_empty() {
            apply(s, &resp.changes).await;
            applied = true;
        }
        let _ = set_meta("cursor", &resp.cursor).await;
        if !resp.more && pending.len() <= MAX_CHANGES {
            break;
        }
    }
    if applied {
        reload(s).await;
    }
    let n = all("outbox").await.len();
    s.sync.set(if !rejected.is_empty() {
        SyncStatus::Error(format!("no se aceptó {}", rejected.join("; ")))
    } else if n > 0 {
        SyncStatus::Pending(n)
    } else {
        SyncStatus::Synced(clock())
    });
}

fn clock() -> String {
    let d = js_sys::Date::new_0();
    format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
}

async fn send(url: &str, key: &str, body: &SyncRequest) -> R<SyncResponse> {
    let res = Request::post(&format!("{url}/sync"))
        .header(KEY_HEADER, key)
        .json(body)
        .map_err(|err| err.to_string())?
        .send()
        .await
        .map_err(|_| "sin conexión con el servidor".to_string())?;
    match res.status() {
        200 => res.json::<SyncResponse>().await.map_err(|err| err.to_string()),
        401 => Err("la clave del equipo no es correcta".into()),
        code => Err(format!("el servidor respondió {code}")),
    }
}

/// Applies rows from other devices: records merge with newest-wins.
async fn apply(s: AppState, changes: &[Change]) {
    let in_matches: Vec<MatchRecord> = changes.iter().filter(|c| c.kind == Kind::Match).filter_map(|c| serde_json::from_value(c.data.clone()).ok()).collect();
    let in_pits: Vec<PitRecord> = changes.iter().filter(|c| c.kind == Kind::Pit).filter_map(|c| serde_json::from_value(c.data.clone()).ok()).collect();
    let mine = db::list_matches().await.unwrap_or_default();
    let m = merge_matches(&mine, &in_matches);
    for r in &m.records {
        if in_matches.iter().any(|x| x.record_id == r.record_id && x.updated_at == r.updated_at) {
            let _ = db::put_match(r).await;
        }
    }
    let p = merge_pits(&db::list_pits().await.unwrap_or_default(), &in_pits);
    for r in &p.records {
        if in_pits.iter().any(|x| x.key() == r.key() && x.updated_at == r.updated_at) {
            let _ = db::put_pit(r).await;
        }
    }
    // Synced records already live on the server: nothing left to export.
    let ids: Vec<String> = in_matches.iter().map(|r| r.record_id.clone()).collect();
    let _ = db::mark_exported(&ids, &browser::iso_now()).await;
    let mut shared = false;
    for c in changes.iter().filter(|c| !matches!(c.kind, Kind::Match | Kind::Pit)) {
        let keep = match (c.kind, shared_one(c.kind, &c.key).await) {
            (Kind::Picklist, Some(old)) => c.updated_at > old.updated_at,
            _ => true,
        };
        if keep {
            let _ = put("remote", &outbox_key(c), &to_js(c)).await;
            shared = true;
        }
    }
    if shared {
        s.remote_rev.update(|n| *n += 1);
    }
}
