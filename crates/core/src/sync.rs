//! Sync protocol shared by the web app and the Worker.
//!
//! The client sends what changed since its last `cursor` and receives what
//! others wrote. Match, pit and picklist rows: the newest `updated_at` wins.
//! Board operations are append-only: the same op id is stored once.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Rows sent per request. D1 on the free plan allows 50 queries per call.
pub const MAX_CHANGES: usize = 40;
/// Rows returned per pull; `more` says whether to ask again.
pub const PULL_LIMIT: usize = 500;
/// D1 keeps rows up to 2 MB; leave room for the other columns.
pub const MAX_DATA_BYTES: usize = 1_900_000;
pub const MAX_KEY_LEN: usize = 200;
/// Header that carries the team key.
pub const KEY_HEADER: &str = "x-team-key";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Match,
    Pit,
    Picklist,
    BoardOp,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Match => "match",
            Kind::Pit => "pit",
            Kind::Picklist => "picklist",
            Kind::BoardOp => "board_op",
        }
    }
    /// Board operations never change once written.
    pub fn append_only(self) -> bool {
        self == Kind::BoardOp
    }
    pub fn parse(s: &str) -> Option<Kind> {
        [Kind::Match, Kind::Pit, Kind::Picklist, Kind::BoardOp].into_iter().find(|k| k.as_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub kind: Kind,
    pub key: String,
    pub updated_at: String,
    pub data: Value,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncRequest {
    #[serde(default)]
    pub cursor: i64,
    /// Random id of the sending device; its own rows are not echoed back.
    pub device: String,
    #[serde(default)]
    pub changes: Vec<Change>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rejected {
    pub kind: Kind,
    pub key: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncResponse {
    pub cursor: i64,
    pub changes: Vec<Change>,
    pub more: bool,
    #[serde(default)]
    pub rejected: Vec<Rejected>,
}

/// Checks the whole request; returns the accepted changes and the rejected ones.
pub fn check_request(req: &SyncRequest) -> Result<(Vec<&Change>, Vec<Rejected>), String> {
    if req.device.is_empty() || req.device.len() > 64 {
        return Err("device inválido".into());
    }
    if req.cursor < 0 {
        return Err("cursor inválido".into());
    }
    if req.changes.len() > MAX_CHANGES {
        return Err(format!("máximo {MAX_CHANGES} cambios por envío"));
    }
    let mut ok = Vec::new();
    let mut bad = Vec::new();
    for c in &req.changes {
        match check_change(c) {
            Ok(()) => ok.push(c),
            Err(reason) => bad.push(Rejected { kind: c.kind, key: c.key.clone(), reason }),
        }
    }
    Ok((ok, bad))
}

pub fn check_change(c: &Change) -> Result<(), String> {
    if c.key.is_empty() || c.key.len() > MAX_KEY_LEN {
        return Err("clave vacía o muy larga".into());
    }
    if c.updated_at.is_empty() || c.updated_at.len() > 40 {
        return Err("updated_at inválido".into());
    }
    if !c.data.is_object() {
        return Err("data debe ser un objeto".into());
    }
    let size = serde_json::to_string(&c.data).map(|s| s.len()).unwrap_or(usize::MAX);
    if size > MAX_DATA_BYTES {
        return Err(format!("muy grande ({size} bytes; máximo {MAX_DATA_BYTES})"));
    }
    Ok(())
}

/// Constant-time comparison of the team key.
pub fn key_matches(given: &str, expected: &str) -> bool {
    if expected.is_empty() || given.len() != expected.len() {
        return false;
    }
    given.bytes().zip(expected.bytes()).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

/// Origins allowed to call the API from a browser.
pub fn origin_allowed(origin: &str) -> bool {
    origin == "https://highaltitude9280.github.io"
        || origin.starts_with("http://localhost:")
        || origin.starts_with("http://127.0.0.1:")
}
