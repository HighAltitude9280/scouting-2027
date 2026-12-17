//! IndexedDB, with the same database, stores and JSON shapes as the TypeScript app, so data
//! captured with either app is visible in the other on the same device.

use rexie::{ObjectStore, Rexie, TransactionMode};
use scouting_core::ftcscout::EventData;
use scouting_core::{MatchRecord, PitRecord};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::JsValue;

use crate::browser::{from_js, to_js};

const DB_NAME: &str = "scouting-2027";
const VERSION: u32 = 1;

thread_local! {
    static DB: RefCell<Option<Rc<Rexie>>> = const { RefCell::new(None) };
}

type R<T> = Result<T, String>;

fn e(err: rexie::Error) -> String {
    format!("IndexedDB: {err}")
}

pub async fn open() -> R<()> {
    let db = Rexie::builder(DB_NAME)
        .version(VERSION)
        .add_object_store(ObjectStore::new("matches").key_path("record_id"))
        .add_object_store(ObjectStore::new("pits").key_path("key"))
        .add_object_store(ObjectStore::new("settings"))
        .add_object_store(ObjectStore::new("events").key_path("code"))
        .add_object_store(ObjectStore::new("exported"))
        .build()
        .await
        .map_err(e)?;
    DB.with(|d| *d.borrow_mut() = Some(Rc::new(db)));
    Ok(())
}

fn db() -> Rc<Rexie> {
    DB.with(|d| d.borrow().clone()).expect("database opened")
}

async fn put(store: &str, value: &JsValue, key: Option<&JsValue>) -> R<()> {
    let db = db();
    let tx = db.transaction(&[store], TransactionMode::ReadWrite).map_err(e)?;
    tx.store(store).map_err(e)?.put(value, key).await.map_err(e)?;
    tx.done().await.map_err(e)?;
    Ok(())
}

async fn get(store: &str, key: &JsValue) -> R<Option<JsValue>> {
    let db = db();
    let tx = db.transaction(&[store], TransactionMode::ReadOnly).map_err(e)?;
    let v = tx.store(store).map_err(e)?.get(key.clone()).await.map_err(e)?;
    Ok(v.filter(|v| !v.is_undefined()))
}

async fn all(store: &str) -> R<Vec<JsValue>> {
    let db = db();
    let tx = db.transaction(&[store], TransactionMode::ReadOnly).map_err(e)?;
    tx.store(store).map_err(e)?.get_all(None, None).await.map_err(e)
}

pub async fn put_match(r: &MatchRecord) -> R<()> {
    put("matches", &to_js(r), None).await
}

pub async fn list_matches() -> R<Vec<MatchRecord>> {
    let mut v: Vec<MatchRecord> = all("matches").await?.iter().filter_map(from_js).collect();
    v.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    Ok(v)
}

pub async fn delete_match(id: &str) -> R<()> {
    let db = db();
    let tx = db.transaction(&["matches"], TransactionMode::ReadWrite).map_err(e)?;
    tx.store("matches").map_err(e)?.delete(JsValue::from_str(id)).await.map_err(e)?;
    tx.done().await.map_err(e)?;
    Ok(())
}

pub async fn put_pit(p: &PitRecord) -> R<()> {
    let mut v = serde_json::to_value(p).map_err(|x| x.to_string())?;
    v["key"] = serde_json::Value::String(p.key());
    put("pits", &to_js(&v), None).await
}

pub async fn list_pits() -> R<Vec<PitRecord>> {
    Ok(all("pits").await?.iter().filter_map(from_js).collect())
}

pub async fn get_setting<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
    get("settings", &JsValue::from_str(key)).await.ok().flatten().and_then(|v| from_js(&v))
}

pub async fn set_setting<T: serde::Serialize>(key: &str, value: &T) -> R<()> {
    put("settings", &to_js(value), Some(&JsValue::from_str(key))).await
}

pub async fn put_event(ev: &EventData) -> R<()> {
    put("events", &to_js(ev), None).await
}

pub async fn get_event(code: &str) -> Option<EventData> {
    get("events", &JsValue::from_str(code)).await.ok().flatten().and_then(|v| from_js(&v))
}

/// Remembers that these records were exported as of `up_to` (an ISO timestamp).
pub async fn mark_exported(ids: &[String], up_to: &str) -> R<()> {
    let db = db();
    let tx = db.transaction(&["exported"], TransactionMode::ReadWrite).map_err(e)?;
    let store = tx.store("exported").map_err(e)?;
    for id in ids {
        store.put(&JsValue::from_str(up_to), Some(&JsValue::from_str(id))).await.map_err(e)?;
    }
    tx.done().await.map_err(e)?;
    Ok(())
}

pub async fn unexported_count(matches: &[MatchRecord]) -> usize {
    let mut n = 0;
    for r in matches {
        let at: Option<String> = get("exported", &JsValue::from_str(&r.record_id)).await.ok().flatten().and_then(|v| v.as_string());
        if at.is_none_or(|at| at < r.updated_at) {
            n += 1;
        }
    }
    n
}
