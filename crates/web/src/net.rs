//! FTCScout over the network, plus the snapshot bundled with the app.

use futures::future::join_all;
use gloo_net::http::Request;
use scouting_core::ftcscout::{build_live_event, parse_snapshot, EventData, API};
use serde_json::Value;

async fn get(path: &str) -> Result<Option<Value>, String> {
    let res = Request::get(&format!("{API}{path}")).send().await.map_err(|err| format!("sin conexión ({err})"))?;
    if res.status() == 404 {
        return Ok(None);
    }
    if !res.ok() {
        return Err(format!("FTCScout {} en {path}", res.status()));
    }
    res.json::<Value>().await.map(Some).map_err(|err| err.to_string())
}

/// Fetches the event live. Fails if the event itself cannot be read.
pub async fn fetch_event(code: &str, season: u32) -> Result<EventData, String> {
    let (u1, u2, u3) = (
        format!("events/{season}/{code}"),
        format!("events/{season}/{code}/teams"),
        format!("events/{season}/{code}/matches"),
    );
    let (ev, teams, matches) = futures::join!(get(&u1), get(&u2), get(&u3));
    let (ev, teams) = match (ev?, teams?) {
        (Some(ev), Some(teams)) => (ev, teams),
        _ => return Err(format!("FTCScout no tiene el evento {code}")),
    };
    let matches = matches?.and_then(|m| m.as_array().cloned()).unwrap_or_default();
    let list = teams.as_array().cloned().unwrap_or_default();
    let detailed = join_all(list.into_iter().map(|t| async move {
        let n = t["teamNumber"].as_u64().unwrap_or(0);
        let (a, b) = (format!("teams/{n}"), format!("teams/{n}/quick-stats?season={season}"));
        let (info, qs) = futures::join!(get(&a), get(&b));
        (t, info.ok().flatten(), qs.ok().flatten())
    }))
    .await;
    Ok(build_live_event(code, &ev, &detailed, &matches, &crate::browser::iso_now()))
}

/// The copy bundled at build time (works offline once the service worker cached it).
pub async fn load_snapshot(code: &str) -> Option<EventData> {
    let res = Request::get(&format!("snapshot/{code}.json")).send().await.ok()?;
    if !res.ok() {
        return None;
    }
    res.json::<Value>().await.ok().map(|v| parse_snapshot(&v))
}
