//! Analysis: next match of our team and the sortable team table.

use leptos::prelude::*;
use scouting_core::analysis::{next_match_for, team_summaries, TeamSummary};
use scouting_core::ftcscout::Source;
use scouting_core::records::Alliance;

use crate::state::state;

#[derive(Clone, Copy, PartialEq)]
enum SortKey {
    Epa,
    SeasonOpr,
    EventOpr,
    Accuracy,
    Reliability,
    TeamNumber,
}

fn f1(x: Option<f64>) -> String {
    x.map_or("—".into(), |x| format!("{x:.1}"))
}

fn pct(x: Option<f64>) -> String {
    x.map_or("—".into(), |x| format!("{} %", (x * 100.0).round()))
}

fn sort_value(r: &TeamSummary, k: SortKey) -> f64 {
    match k {
        SortKey::Epa => r.epa.unwrap_or(-1.0),
        SortKey::SeasonOpr => r.season_opr.map_or(-1.0, |o| o.tot),
        SortKey::EventOpr => r.event_opr.map_or(-1.0, |o| o.tot),
        SortKey::Accuracy => r.accuracy.unwrap_or(-1.0),
        SortKey::Reliability => r.reliability.unwrap_or(-1.0),
        SortKey::TeamNumber => -f64::from(r.team_number),
    }
}

fn local_time(iso: &str) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(iso));
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &"hour".into(), &"2-digit".into());
    let _ = js_sys::Reflect::set(&opts, &"minute".into(), &"2-digit".into());
    d.to_locale_time_string_with_options("es-MX", &opts).into()
}

#[component]
pub fn AnalysisView() -> impl IntoView {
    let s = state();
    let sort = RwSignal::new(SortKey::SeasonOpr);
    let rows = Memo::new(move |_| s.event.with(|ev| ev.as_ref().map(|e| s.records.with(|r| team_summaries(r, e)))).unwrap_or_default());

    let th = move |k: SortKey, label: &'static str| view! {
        <th class=move || { if sort.get() == k { "sorted" } else { "" } } role="button" on:click=move |_| sort.set(k)>{label}</th>
    };

    view! {
        {move || match s.event.get() {
            None => view! { <section class="view"><p class="muted">"Sin datos del evento. Ve a Ajustes y actualiza FTCScout."</p></section> }.into_any(),
            Some(event) => {
                let team = s.settings.get().team_number;
                let records = s.records.get();
                let pits = s.pits.get();
                let code = event.code.clone();
                let next = next_match_for(team, &event);
                let source = match event.source { Source::Live => "en vivo", Source::Cache => "última copia guardada", Source::Snapshot => "snapshot del 16-dic" };
                let fetched = event.fetched_at.chars().take(16).collect::<String>().replace('T', " ");
                let by_team = move |n: u32| rows.with(|rs| rs.iter().find(|r| r.team_number == n).cloned());
                let start_tiles = {
                    let records = records.clone();
                    let code = code.clone();
                    move |n: u32| {
                        let mut seen: Vec<String> = vec![];
                        for r in records.iter().filter(|r| r.event_code == code && r.team_number == Some(n)) {
                            if let Some(t) = &r.auto_start_tile {
                                if !seen.contains(t) { seen.push(t.clone()); }
                            }
                        }
                        seen.join(", ")
                    }
                };
                let last_note = {
                    let records = records.clone();
                    let code = code.clone();
                    move |n: u32| records.iter().rev().find(|r| r.event_code == code && r.team_number == Some(n) && !r.notes.trim().is_empty()).map(|r| r.notes.clone())
                };
                let next_view = match next {
                    Some(nm) => {
                        let when = nm.scheduled_start_time.as_deref().map(|t| format!(" · {}", local_time(t))).unwrap_or_default();
                        let cards = nm.partners.iter().map(|n| (*n, "Aliado")).chain(nm.rivals.iter().map(|n| (*n, "Rival"))).map(|(n, side)| {
                            let r = by_team(n);
                            let tiles = start_tiles(n);
                            view! {
                                <div class={ if side == "Rival" { "team-card rival" } else { "team-card ally" } }>
                                    <b>{format!("{side} {n}")}</b>
                                    <span>{r.as_ref().map(|r| r.name.clone()).unwrap_or_default()}</span>
                                    <span>{format!("OPR temp. {} · EPA {} ({} m)", f1(r.as_ref().and_then(|r| r.season_opr.map(|o| o.tot))), f1(r.as_ref().and_then(|r| r.epa)), r.as_ref().map_or(0, |r| r.scouted))}</span>
                                    <span>{format!("Acierto {} · Conf. {}", pct(r.as_ref().and_then(|r| r.accuracy)), pct(r.as_ref().and_then(|r| r.reliability)))}</span>
                                    <span>{format!("Inicio AUTO: {}", if tiles.is_empty() { "—".to_string() } else { tiles })}</span>
                                    {last_note(n).map(|t| view! { <span class="note">{format!("“{t}”")}</span> })}
                                </div>
                            }
                        }).collect_view();
                        view! {
                            <p><b>{nm.label.clone()}</b>{format!(" · alianza {}{when}", if nm.alliance == Alliance::Red { "roja" } else { "azul" })}</p>
                            <div class="next-grid">{cards}</div>
                        }.into_any()
                    }
                    None => view! { <p class="muted">"El calendario todavía no está publicado en FTCScout. Actualiza en Ajustes cuando salga."</p> }.into_any(),
                };
                view! {
                    <section class="view analysis">
                        <h2>{format!("Análisis · {}", event.name)}</h2>
                        <p class="muted">{format!("FTCScout: {source} ({fetched}). EPA = puntos estimados por robot con nuestro scouting (cada pelota en la CELL vale 2.5).")}</p>
                        <div class="card" data-testid="next-match">
                            <h3>{format!("Próximo match de {team}")}</h3>
                            {next_view}
                        </div>
                        <div class="table-wrap">
                        <table class="summary" data-testid="summary">
                            <thead><tr>
                                {th(SortKey::TeamNumber, "Equipo")}<th>"Nombre"</th>{th(SortKey::SeasonOpr, "OPR temp.")}<th>"Rank mundial"</th>
                                {th(SortKey::EventOpr, "OPR evento")}<th>"Scout (m)"</th>{th(SortKey::Epa, "EPA")}<th>"Piso–techo"</th><th>"AUTO"</th>
                                {th(SortKey::Accuracy, "Acierto")}<th>"Ciclo"</th>{th(SortKey::Reliability, "Conf.")}<th>"Pit"</th>
                            </tr></thead>
                            <tbody>
                                {move || {
                                    let k = sort.get();
                                    let mut v = rows.get();
                                    v.sort_by(|a, b| sort_value(b, k).total_cmp(&sort_value(a, k)));
                                    let code = code.clone();
                                    let pits = pits.clone();
                                    v.into_iter().map(|r| {
                                        let has_pit = pits.iter().any(|p| p.event_code == code && p.team_number == Some(r.team_number));
                                        view! {
                                            <tr class={ if r.team_number == team { "us" } else { "" } } data-testid=format!("row-{}", r.team_number)>
                                                <td>{r.team_number}</td>
                                                <td>{r.name.clone()}</td>
                                                <td>{f1(r.season_opr.map(|o| o.tot))}</td>
                                                <td>{r.season_opr.and_then(|o| o.world_rank).map_or("—".into(), |w| w.to_string())}</td>
                                                <td>{f1(r.event_opr.map(|o| o.tot))}</td>
                                                <td>{r.scouted}</td>
                                                <td data-testid=format!("epa-{}", r.team_number)>{f1(r.epa)}</td>
                                                <td>{r.floor.map_or("—".into(), |fl| format!("{}–{}", f1(Some(fl)), f1(r.ceiling)))}</td>
                                                <td>{f1(r.auto_epa)}</td>
                                                <td>{pct(r.accuracy)}</td>
                                                <td>{r.cycle_median.map_or("—".into(), |c| format!("{} s", f1(Some(c))))}</td>
                                                <td>{pct(r.reliability)}</td>
                                                <td>{if has_pit { "✓" } else { "" }}</td>
                                            </tr>
                                        }
                                    }).collect_view()
                                }}
                            </tbody>
                        </table>
                        </div>
                    </section>
                }.into_any()
            }
        }}
    }
}
