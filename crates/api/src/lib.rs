//! Sync API for the scouting app: a Cloudflare Worker over D1.
//!
//! `GET /health` answers without a key. `POST /sync` needs the team key in
//! the `x-team-key` header and follows the protocol in `scouting_core::sync`.

use scouting_core::sync::{check_request, key_matches, origin_allowed, Change, Kind, SyncRequest, SyncResponse, KEY_HEADER, PULL_LIMIT};
use serde::Deserialize;
use worker::wasm_bindgen::JsValue;
use worker::*;

#[derive(Deserialize)]
struct Row {
    kind: String,
    key: String,
    updated_at: String,
    data: String,
    device: String,
    seq: i64,
}

const UPSERT_NEWEST: &str = "INSERT INTO items (kind, key, updated_at, data, device, seq) \
     VALUES (?1, ?2, ?3, ?4, ?5, (SELECT COALESCE(MAX(seq), 0) + 1 FROM items)) \
     ON CONFLICT (kind, key) DO UPDATE SET updated_at = excluded.updated_at, data = excluded.data, \
     device = excluded.device, seq = excluded.seq WHERE excluded.updated_at > items.updated_at";
const INSERT_ONCE: &str = "INSERT INTO items (kind, key, updated_at, data, device, seq) \
     VALUES (?1, ?2, ?3, ?4, ?5, (SELECT COALESCE(MAX(seq), 0) + 1 FROM items)) \
     ON CONFLICT (kind, key) DO NOTHING";
const PULL: &str = "SELECT kind, key, updated_at, data, device, seq FROM items WHERE seq > ?1 ORDER BY seq LIMIT ?2";

fn cors(mut resp: Response, origin: &Option<String>) -> Result<Response> {
    let h = resp.headers_mut();
    if let Some(o) = origin.as_deref().filter(|o| origin_allowed(o)) {
        h.set("Access-Control-Allow-Origin", o)?;
        h.set("Vary", "Origin")?;
        h.set("Access-Control-Allow-Methods", "GET, POST, OPTIONS")?;
        h.set("Access-Control-Allow-Headers", &format!("content-type, {KEY_HEADER}"))?;
        h.set("Access-Control-Max-Age", "86400")?;
    }
    Ok(resp)
}

fn error(msg: &str, status: u16) -> Result<Response> {
    Ok(Response::from_json(&serde_json::json!({ "error": msg }))?.with_status(status))
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let origin = req.headers().get("Origin")?;
    // Errors also carry CORS headers, so the browser can read them.
    let resp = match route(req, env).await {
        Ok(r) => r,
        Err(err) => {
            console_error!("sync failed: {err}");
            error("Error interno del servidor", 500)?
        }
    };
    cors(resp, &origin)
}

async fn route(mut req: Request, env: Env) -> Result<Response> {
    match (req.method(), req.path().as_str()) {
        (Method::Options, _) => Response::empty().map(|r| r.with_status(204)),
        (Method::Get, "/health") => Response::from_json(&serde_json::json!({ "ok": true })),
        (Method::Post, "/sync") => {
            let expected = env.secret("TEAM_KEY").map(|s| s.to_string()).unwrap_or_default();
            let given = req.headers().get(KEY_HEADER)?.unwrap_or_default();
            if !key_matches(&given, &expected) {
                error("Falta la clave del equipo o no es correcta", 401)
            } else {
                match req.json::<SyncRequest>().await {
                    Ok(body) => sync(&env.d1("DB")?, body).await,
                    Err(_) => error("JSON inválido", 400),
                }
            }
        }
        _ => error("No existe", 404),
    }
}

async fn sync(db: &D1Database, req: SyncRequest) -> Result<Response> {
    let (accepted, rejected) = match check_request(&req) {
        Ok(x) => x,
        Err(msg) => return error(&msg, 400),
    };
    let mut stmts = Vec::with_capacity(accepted.len());
    for c in &accepted {
        let sql = if c.kind.append_only() { INSERT_ONCE } else { UPSERT_NEWEST };
        let args: [JsValue; 5] = [
            c.kind.as_str().into(),
            c.key.as_str().into(),
            c.updated_at.as_str().into(),
            serde_json::to_string(&c.data)?.into(),
            req.device.as_str().into(),
        ];
        stmts.push(db.prepare(sql).bind(&args)?);
    }
    if !stmts.is_empty() {
        db.batch(stmts).await?;
    }
    let rows: Vec<Row> = db
        .prepare(PULL)
        .bind(&[JsValue::from(req.cursor as f64), JsValue::from(PULL_LIMIT as f64)])?
        .all()
        .await?
        .results()?;
    let more = rows.len() == PULL_LIMIT;
    let cursor = rows.last().map_or(req.cursor, |r| r.seq);
    let changes = rows
        .into_iter()
        .filter(|r| r.device != req.device)
        .filter_map(|r| {
            Some(Change { kind: Kind::parse(&r.kind)?, key: r.key, updated_at: r.updated_at, data: serde_json::from_str(&r.data).ok()? })
        })
        .collect();
    Response::from_json(&SyncResponse { cursor, changes, more, rejected })
}
