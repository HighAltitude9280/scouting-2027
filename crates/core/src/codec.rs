//! Moving records between devices: QR payloads, file bundles and merging.
//! Formats are byte-compatible with the TypeScript app.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

use crate::records::{MatchRecord, PitRecord};
use crate::schema::schema_version;

// ---------- QR ----------
// Payload: HA1|<record_id>|<part>|<total>|<chunk of lz-string compressToEncodedURIComponent(JSON)>
const QR_PREFIX: &str = "HA1";
/// Characters per QR; comfortable for an iPad camera.
pub const DEFAULT_QR_MAX: usize = 900;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodecError(pub String);

impl std::fmt::Display for CodecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for CodecError {}

fn err<T>(msg: &str) -> Result<T, CodecError> {
    Err(CodecError(msg.to_string()))
}

pub fn encode_record_qr(r: &MatchRecord, max_len: usize) -> Result<Vec<String>, CodecError> {
    let json = serde_json::to_string(r).expect("record serializes");
    chunk_qr(QR_PREFIX, &r.record_id, &json, max_len)
}

/// Pit QRs: prefix `HP1`, id = the pit key (`<EVENT>-<team>`). Photos never travel by QR;
/// `photo_files` keeps their names so the receiver can keep the photos it already has.
const PIT_QR_PREFIX: &str = "HP1";

pub fn encode_pit_qr(p: &PitRecord, max_len: usize) -> Result<Vec<String>, CodecError> {
    let mut light = p.clone();
    light.photos.clear();
    let json = serde_json::to_string(&light).expect("pit serializes");
    chunk_qr(PIT_QR_PREFIX, &p.key(), &json, max_len)
}

fn chunk_qr(prefix: &str, id: &str, json: &str, max_len: usize) -> Result<Vec<String>, CodecError> {
    let data = lz_str::compress_to_encoded_uri_component(json);
    let header_len = format!("{prefix}|{id}|99|99|").len();
    let room = max_len.saturating_sub(header_len);
    if room < 50 {
        return err("QR demasiado chico");
    }
    // The compressed alphabet is ASCII, so byte chunks are character chunks.
    let chunks: Vec<&str> = data.as_bytes().chunks(room).map(|c| std::str::from_utf8(c).unwrap()).collect();
    if chunks.len() > 99 {
        return err("Registro demasiado grande para QR: usa archivo");
    }
    let total = chunks.len();
    Ok(chunks
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{prefix}|{id}|{}|{total}|{c}", i + 1))
        .collect())
}

/// What a complete set of QR parts turned out to be.
#[derive(Debug, Clone, PartialEq)]
pub enum Scanned {
    Match(MatchRecord),
    Pit(PitRecord),
}

#[derive(Debug, Default)]
struct Parts {
    total: usize,
    chunks: BTreeMap<usize, String>,
}

/// Collects QR parts (any order, repeats allowed) and returns the record once complete.
#[derive(Debug, Default)]
pub struct QrAssembler {
    parts: HashMap<String, Parts>,
}

impl QrAssembler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Match QRs only (the TypeScript app's format).
    pub fn add(&mut self, text: &str) -> Result<Option<MatchRecord>, CodecError> {
        match self.add_any(text)? {
            Some(Scanned::Match(r)) => Ok(Some(r)),
            Some(Scanned::Pit(_)) => err("Este QR es de pit"),
            None => Ok(None),
        }
    }

    /// Match or pit QRs.
    pub fn add_any(&mut self, text: &str) -> Result<Option<Scanned>, CodecError> {
        let not_ours = || CodecError("Este QR no es de la app de scouting".into());
        let mut it = text.trim().splitn(5, '|');
        let prefix = it.next().filter(|p| *p == QR_PREFIX || *p == PIT_QR_PREFIX).ok_or_else(not_ours)?;
        let id = it.next().filter(|s| !s.is_empty()).ok_or_else(not_ours)?;
        let part: usize = it.next().and_then(|s| s.parse().ok()).ok_or_else(not_ours)?;
        let total: usize = it.next().and_then(|s| s.parse().ok()).ok_or_else(not_ours)?;
        let chunk = it.next().ok_or_else(not_ours)?;
        let entry = self.parts.entry(id.to_string()).or_insert_with(|| Parts { total, ..Default::default() });
        entry.chunks.insert(part, chunk.to_string());
        if entry.chunks.len() < entry.total {
            return Ok(None);
        }
        let joined: String = (1..=entry.total).map(|i| entry.chunks.get(&i).map(String::as_str).unwrap_or("")).collect();
        let damaged = || CodecError("QR incompleto o dañado".into());
        let wide = lz_str::decompress_from_encoded_uri_component(joined.as_str()).ok_or_else(damaged)?;
        let json = String::from_utf16(&wide).map_err(|_| damaged())?;
        if prefix == PIT_QR_PREFIX {
            serde_json::from_str(&json).map(|p| Some(Scanned::Pit(p))).map_err(|_| damaged())
        } else {
            serde_json::from_str(&json).map(|r| Some(Scanned::Match(r))).map_err(|_| damaged())
        }
    }

    pub fn progress(&self, id: &str) -> Option<(usize, usize)> {
        self.parts.get(id).map(|p| (p.chunks.len(), p.total))
    }
}

// ---------- File bundle ----------
const BUNDLE_FORMAT: &str = "scouting-2027";

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Bundle {
    pub matches: Vec<MatchRecord>,
    pub pits: Vec<PitRecord>,
}

pub fn encode_bundle(b: &Bundle, exported_at: &str) -> String {
    let v = serde_json::json!({
        "format": BUNDLE_FORMAT,
        "schema_version": schema_version(),
        "exported_at": exported_at,
        "matches": b.matches,
        "pits": b.pits,
    });
    v.to_string()
}

pub fn decode_bundle(text: &str) -> Result<Bundle, CodecError> {
    let v: Value = serde_json::from_str(text).map_err(|_| CodecError("El archivo no es JSON".into()))?;
    let foreign = || CodecError("Este archivo no es un respaldo de la app de scouting".into());
    if v.get("format").and_then(Value::as_str) != Some(BUNDLE_FORMAT)
        || !v.get("matches").is_some_and(Value::is_array)
        || !v.get("pits").is_some_and(Value::is_array)
    {
        return Err(foreign());
    }
    let matches = serde_json::from_value(v["matches"].clone())
        .map_err(|e| CodecError(format!("Registro de match inválido en el archivo: {e}")))?;
    let pits = serde_json::from_value(v["pits"].clone())
        .map_err(|e| CodecError(format!("Registro de pit inválido en el archivo: {e}")))?;
    Ok(Bundle { matches, pits })
}

// ---------- Merge ----------
#[derive(Debug, Clone, PartialEq)]
pub struct MergeResult<T> {
    pub records: Vec<T>,
    pub added: usize,
    pub updated: usize,
    pub unchanged: usize,
}

fn merge_by<T: Clone>(mine: &[T], incoming: &[T], key: impl Fn(&T) -> String, updated_at: impl Fn(&T) -> &str) -> MergeResult<T> {
    let mut records: Vec<T> = Vec::new();
    let mut index: HashMap<String, usize> = HashMap::new();
    for r in mine {
        let k = key(r);
        match index.get(&k) {
            Some(&i) => records[i] = r.clone(),
            None => {
                index.insert(k, records.len());
                records.push(r.clone());
            }
        }
    }
    let (mut added, mut updated, mut unchanged) = (0, 0, 0);
    for r in incoming {
        let k = key(r);
        match index.get(&k) {
            None => {
                index.insert(k, records.len());
                records.push(r.clone());
                added += 1;
            }
            Some(&i) if updated_at(r) > updated_at(&records[i]) => {
                records[i] = r.clone();
                updated += 1;
            }
            Some(_) => unchanged += 1,
        }
    }
    MergeResult { records, added, updated, unchanged }
}

/// Newer `updated_at` wins; ids never duplicate.
pub fn merge_matches(mine: &[MatchRecord], incoming: &[MatchRecord]) -> MergeResult<MatchRecord> {
    merge_by(mine, incoming, |r| r.record_id.clone(), |r| r.updated_at.as_str())
}

/// Pits merge by event and team; newer wins.
/// A newer pit that lists a photo it does not carry (it came by QR) keeps the copy we had.
pub fn merge_pits(mine: &[PitRecord], incoming: &[PitRecord]) -> MergeResult<PitRecord> {
    let mut out = merge_by(mine, incoming, PitRecord::key, |r| r.updated_at.as_str());
    for r in &mut out.records {
        let Some(old) = mine.iter().find(|m| m.key() == r.key()) else { continue };
        for name in r.photo_files.clone() {
            if !r.photos.contains_key(&name) {
                if let Some(data) = old.photos.get(&name) {
                    r.photos.insert(name, data.clone());
                }
            }
        }
    }
    out
}
