//! Analysis: next match of our team and the team table (tier, picklist tag, trend,
//! sort by any column, search and quick filters).

use leptos::prelude::*;
use leptos::task::spawn_local;
use scouting_core::analysis::{next_match_for, team_summaries, TeamSummary};
use scouting_core::ftcscout::Source;
use scouting_core::picklist::{Picklist, Tag};
use scouting_core::records::Alliance;
use scouting_core::score::robot_points;
use scouting_core::sync::Kind;
use scouting_core::tiers::{tiers, Tier, MIN_SCOUTED};
use std::collections::HashMap;

use crate::icons::icon;
use crate::state::state;

#[derive(Clone, Copy, PartialEq)]
enum SortKey {
    Tier,
    Epa,
    SeasonOpr,
    WorldRank,
    EventOpr,
    Auto,
    Accuracy,
    Cycle,
    Reliability,
    Scouted,
    TeamNumber,
}

#[derive(Clone, Copy, PartialEq)]
enum Filter {
    Scouted,
    Pit,
    Wanted,
    HideAvoid,
}

fn f1(x: f64) -> String {
    format!("{x:.1}")
}

fn pct(x: f64) -> String {
    format!("{} %", (x * 100.0).round())
}

fn sort_value(r: &TeamSummary, k: SortKey, tier: Option<f64>) -> f64 {
    match k {
        SortKey::Tier => tier.unwrap_or(-1.0),
        SortKey::Epa => r.epa.unwrap_or(-1.0),
        SortKey::SeasonOpr => r.season_opr.map_or(-1.0, |o| o.tot),
        SortKey::WorldRank => r.season_opr.and_then(|o| o.world_rank).map_or(-1e9, |w| -f64::from(w)),
        SortKey::EventOpr => r.event_opr.map_or(-1.0, |o| o.tot),
        SortKey::Auto => r.auto_epa.unwrap_or(-1.0),
        SortKey::Accuracy => r.accuracy.unwrap_or(-1.0),
        SortKey::Cycle => r.cycle_median.map_or(-1e9, |c| -c),
        SortKey::Reliability => r.reliability.unwrap_or(-1.0),
        SortKey::Scouted => r.scouted as f64,
        SortKey::TeamNumber => -f64::from(r.team_number),
    }
}

pub(crate) fn local_time(iso: &str) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(iso));
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &"hour".into(), &"2-digit".into());
    let _ = js_sys::Reflect::set(&opts, &"minute".into(), &"2-digit".into());
    d.to_locale_time_string_with_options("es-MX", &opts).into()
}

fn tier_class(t: Tier) -> &'static str {
    match t {
        Tier::S => "tier s",
        Tier::A => "tier a",
        Tier::B => "tier b",
        Tier::C => "tier c",
    }
}

pub fn tag_chip(tag: Tag) -> Option<AnyView> {
    let (cls, text) = match tag {
        Tag::Top => ("tag top", "★ TOP"),
        Tag::Pick => ("tag pick", "✓ PICK"),
        Tag::Avoid => ("tag avoid", "✕ EVITAR"),
        Tag::None => return None,
    };
    Some(view! { <span class=cls>{text}</span> }.into_any())
}

/// Points per scouted match, oldest first, as a tiny line.
fn sparkline(points: &[f64]) -> AnyView {
    if points.len() < 2 {
        return view! { <span class="none">"1 match"</span> }.into_any();
    }
    let (w, h) = (64.0, 20.0);
    let max = points.iter().copied().fold(1.0_f64, f64::max);
    let step = w / (points.len() - 1) as f64;
    let d: String = points
        .iter()
        .enumerate()
        .map(|(i, p)| format!("{}{:.1},{:.1}", if i == 0 { "M" } else { "L" }, i as f64 * step, h - 2.0 - p / max * (h - 4.0)))
        .collect();
    let up = points.last() >= points.first();
    let svg = format!(
        r#"<svg viewBox="0 0 {w} {h}" width="{w}" height="{h}" aria-hidden="true"><path d="{d}" fill="none" stroke="{}" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round"/></svg>"#,
        if up { "#22BF90" } else { "#FF7A7E" }
    );
    view! { <span class="spark" title=format!("{} matches scouteados", points.len()) inner_html=svg></span> }.into_any()
}

#[component]
pub fn AnalysisView() -> impl IntoView {
    let s = state();
    let sort = RwSignal::new(SortKey::SeasonOpr);
    let query = RwSignal::new(String::new());
    let filters: RwSignal<Vec<Filter>> = RwSignal::new(vec![]);
    let rows = Memo::new(move |_| s.event.with(|ev| ev.as_ref().map(|e| s.records.with(|r| team_summaries(r, e)))).unwrap_or_default());
    let tier_map = Memo::new(move |_| rows.with(|r| tiers(r).into_iter().map(|(t, tier, x)| (t, (tier, x))).collect::<HashMap<_, _>>()));
    // Picklist tags, from the shared picklist of this event.
    let tags: RwSignal<HashMap<u32, Tag>> = RwSignal::new(HashMap::new());
    Effect::new(move |_| {
        let code = s.settings.with(|x| x.event_code.clone());
        s.remote_rev.track();
        spawn_local(async move {
            let p = crate::sync::shared_one(Kind::Picklist, &code).await.and_then(|c| serde_json::from_value::<Picklist>(c.data).ok());
            tags.set(p.map(|p| p.entries.iter().map(|e| (e.team, e.tag)).collect()).unwrap_or_default());
        });
    });

    let th = move |k: SortKey, label: &'static str, title: &'static str| view! {
        <th class=move || { if sort.get() == k { "sorted" } else { "" } } role="button" title=title aria-sort=move || if sort.get() == k { "descending" } else { "none" }
            on:click=move |_| sort.set(k)>{label}</th>
    };
    let chip = move |f: Filter, label: &'static str| view! {
        <button type="button" class=move || if filters.with(|v| v.contains(&f)) { "chip filter on" } else { "chip filter" }
            aria-pressed=move || filters.with(|v| v.contains(&f)).to_string()
            on:click=move |_| filters.update(|v| if let Some(i) = v.iter().position(|x| *x == f) { v.remove(i); } else { v.push(f); })>{label}</button>
    };

    view! {
        {move || match s.event.get() {
            None => view! { <section class="view"><div class="empty">{icon("analysis")}<h3>"Sin datos del evento"</h3><p>"Ve a Ajustes y actualiza FTCScout."</p></div></section> }.into_any(),
            Some(event) => {
                let team = s.settings.get().team_number;
                let records = s.records.get();
                let pits = s.pits.get();
                let code = event.code.clone();
                let next = next_match_for(team, &event);
                let source = match event.source { Source::Live => "en vivo", Source::Cache => "última copia guardada", Source::Snapshot => "snapshot del 16-dic" };
                let fetched = event.fetched_at.chars().take(16).collect::<String>().replace('T', " ");
                let by_team = move |n: u32| rows.with(|rs| rs.iter().find(|r| r.team_number == n).cloned());
                let mine: Vec<_> = records.iter().filter(|r| r.event_code == code).cloned().collect();
                let start_tiles = {
                    let mine = mine.clone();
                    move |n: u32| {
                        let mut seen: Vec<String> = vec![];
                        for r in mine.iter().filter(|r| r.team_number == Some(n)) {
                            if let Some(t) = &r.auto_start_tile {
                                if !seen.contains(t) { seen.push(t.clone()); }
                            }
                        }
                        seen.join(", ")
                    }
                };
                let last_note = {
                    let mine = mine.clone();
                    move |n: u32| mine.iter().rev().find(|r| r.team_number == Some(n) && !r.notes.trim().is_empty()).map(|r| r.notes.clone())
                };
                let trend: HashMap<u32, Vec<f64>> = {
                    let mut m: HashMap<u32, Vec<f64>> = HashMap::new();
                    let mut sorted = mine.clone();
                    sorted.sort_by(|a, b| a.updated_at.cmp(&b.updated_at));
                    for r in &sorted {
                        if let Some(n) = r.team_number { m.entry(n).or_default().push(robot_points(r).total) }
                    }
                    m
                };
                let has_pit = {
                    let code = code.clone();
                    move |n: u32| pits.iter().any(|p| p.event_code == code && p.team_number == Some(n))
                };
                let next_view = match next {
                    Some(nm) => {
                        let when = nm.scheduled_start_time.as_deref().map(|t| format!(" · {}", local_time(t))).unwrap_or_default();
                        let cards = nm.partners.iter().map(|n| (*n, "Aliado")).chain(nm.rivals.iter().map(|n| (*n, "Rival"))).map(|(n, side)| {
                            let r = by_team(n);
                            let tiles = start_tiles(n);
                            let tier = tier_map.with(|m| m.get(&n).copied());
                            let stat = |k: &'static str, v: Option<String>| v.map(|v| view! { <div><span>{k}</span><b>{v}</b></div> });
                            let scouted = r.as_ref().map_or(0, |r| r.scouted);
                            view! {
                                <div class={ if side == "Rival" { "team-card rival" } else { "team-card ally" } }>
                                    <div class="tc-head">
                                        <b>{format!("{side} {n}")}</b>
                                        {tier.map(|(t, x)| view! { <span class=tier_class(t)>{format!("{} {:.1}", t.letter(), x)}</span> })}
                                    </div>
                                    <span class="tc-name">{r.as_ref().map(|r| r.name.clone()).unwrap_or_default()}</span>
                                    <div class="kv">
                                        {stat("OPR temp.", r.as_ref().and_then(|r| r.season_opr.map(|o| f1(o.tot))))}
                                        {stat("EPA", r.as_ref().and_then(|r| r.epa.map(f1)))}
                                        {stat("Acierto", r.as_ref().and_then(|r| r.accuracy.map(pct)))}
                                        {stat("Conf.", r.as_ref().and_then(|r| r.reliability.map(pct)))}
                                    </div>
                                    <span class="small muted">{format!("{scouted} m scouteados · Inicio AUTO: {}", if tiles.is_empty() { "sin dato".to_string() } else { tiles })}</span>
                                    {last_note(n).map(|t| view! { <span class="note">{format!("“{t}”")}</span> })}
                                </div>
                            }
                        }).collect_view();
                        view! {
                            <p class="nm-line"><b>{nm.label.clone()}</b>
                                <span class=if nm.alliance == Alliance::Red { "chip al-red" } else { "chip al-blue" }>{if nm.alliance == Alliance::Red { "Alianza roja" } else { "Alianza azul" }}</span>
                                <span class="muted">{when}</span>
                                {let l = nm.label.clone(); view! {
                                    <button type="button" class="primary nm-open" data-testid="next-open-board" on:click=move |_| s.open_board.set(Some(l.clone()))>
                                        {icon("board")}"Abrir en el board"
                                    </button>
                                }}</p>
                            <div class="next-grid">{cards}</div>
                        }.into_any()
                    }
                    None => view! { <p class="muted">"El calendario todavía no está publicado en FTCScout. Actualiza en Ajustes cuando salga."</p> }.into_any(),
                };
                // Columns that have data for at least one team; the others are not shown.
                let any_event_opr = rows.with(|r| r.iter().any(|x| x.event_opr.is_some()));
                let any_scouting = rows.with(|r| r.iter().any(|x| x.scouted > 0));
                let any_cycle = rows.with(|r| r.iter().any(|x| x.cycle_median.is_some()));
                let scout_cols = 6 + usize::from(any_cycle);
                let total = rows.with(|r| r.len());
                let filtered = {
                    let has_pit = has_pit.clone();
                    move || {
                        let q = query.get().trim().to_lowercase();
                        let fs = filters.get();
                        let tg = tags.get();
                        let mut v: Vec<TeamSummary> = rows.get().into_iter().filter(|r| {
                            let tag = tg.get(&r.team_number).copied().unwrap_or_default();
                            (q.is_empty() || r.team_number.to_string().contains(&q) || r.name.to_lowercase().contains(&q))
                                && (!fs.contains(&Filter::Scouted) || r.scouted > 0)
                                && (!fs.contains(&Filter::Pit) || has_pit(r.team_number))
                                && (!fs.contains(&Filter::Wanted) || matches!(tag, Tag::Top | Tag::Pick))
                                && (!fs.contains(&Filter::HideAvoid) || tag != Tag::Avoid)
                        }).collect();
                        let k = sort.get();
                        let tm = tier_map.get();
                        v.sort_by(|a, b| {
                            sort_value(b, k, tm.get(&b.team_number).map(|x| x.1)).total_cmp(&sort_value(a, k, tm.get(&a.team_number).map(|x| x.1)))
                        });
                        v
                    }
                };
                let filtered2 = filtered.clone();
                view! {
                    <section class="view analysis">
                        <div class="toolbar">
                            <div>
                                <p class="label-caps">"Análisis"</p>
                                <h2>{format!("Equipos · {}", event.code)}</h2>
                                <p class="muted small">{format!("{} · FTCScout {source} ({fetched})", event.name)}</p>
                            </div>
                        </div>
                        <div class="card next-card" data-testid="next-match">
                            <h3>{icon("calendar")}{format!(" Próximo match de {team}")}</h3>
                            {next_view}
                        </div>
                        <div class="filters">
                            <label class="search">
                                {icon("search")}
                                <input data-testid="analysis-search" placeholder="Buscar # o nombre…" aria-label="Buscar equipo"
                                    prop:value=move || query.get() on:input=move |ev| query.set(event_target_value(&ev)) />
                            </label>
                            <div class="chips">
                                {chip(Filter::Scouted, "Con scouting")}
                                {chip(Filter::Pit, "Con pit")}
                                {chip(Filter::Wanted, "TOP y PICK")}
                                {chip(Filter::HideAvoid, "Ocultar EVITAR")}
                            </div>
                            <span class="count muted small" data-testid="analysis-count">{move || format!("{}/{}", filtered2().len(), total)}</span>
                        </div>
                        <div class="table-wrap">
                        <table class="summary" data-testid="summary">
                            <thead><tr>
                                <th>"Rk"</th>
                                {th(SortKey::TeamNumber, "Equipo", "Número de equipo")}
                                <th>"Pick"</th>
                                {th(SortKey::Tier, "Tier", "S/A/B/C por lugar: EPA con ≥ 2 matches scouteados, si no OPR de temporada")}
                                {th(SortKey::SeasonOpr, "OPR temp.", "OPR de temporada (FTCScout)")}
                                {th(SortKey::WorldRank, "Mundial", "Rank mundial de temporada")}
                                {any_event_opr.then(|| th(SortKey::EventOpr, "OPR evento", "OPR en este evento"))}
                                {any_scouting.then(|| view! {
                                    {th(SortKey::Scouted, "Scout", "Matches scouteados")}
                                    {th(SortKey::Epa, "EPA", "Puntos por robot, de nuestro scouting")}
                                    <th title="Peor y mejor match scouteado">"Piso–techo"</th>
                                    {th(SortKey::Auto, "AUTO", "Puntos de AUTO, de nuestro scouting")}
                                    {th(SortKey::Accuracy, "Acierto", "Pelotas dentro / intentadas")}
                                    {any_cycle.then(|| th(SortKey::Cycle, "Ciclo", "Mediana del ciclo de TELEOP"))}
                                    {th(SortKey::Reliability, "Conf.", "Matches al 100 % operativo")}
                                    <th title="Puntos por match scouteado">"Tend."</th>
                                })}
                                <th>"Pit"</th>
                            </tr></thead>
                            <tbody>
                                {move || {
                                    let tm = tier_map.get();
                                    let tg = tags.get();
                                    let trend = trend.clone();
                                    let has_pit = has_pit.clone();
                                    filtered().into_iter().enumerate().map(|(i, r)| {
                                        let n = r.team_number;
                                        let tier = tm.get(&n).copied();
                                        let tag = tg.get(&n).copied().unwrap_or_default();
                                        let scouted = r.scouted > 0;
                                        let pts = trend.get(&n).cloned().unwrap_or_default();
                                        let tier_by = if r.scouted >= MIN_SCOUTED { "por EPA" } else { "por OPR de temporada" };
                                        view! {
                                            <tr class={ if n == team { "us" } else { "" } } data-testid=format!("row-{n}")>
                                                <td class="rk">{format!("#{}", i + 1)}</td>
                                                <td class="team"><b>{n}</b><span>{r.name.clone()}</span></td>
                                                <td>{tag_chip(tag)}</td>
                                                <td>{tier.map(|(t, x)| view! { <span class=tier_class(t) title=tier_by>{format!("{} {:.1}", t.letter(), x)}</span> })}</td>
                                                <td class="num-strong">{r.season_opr.map(|o| f1(o.tot))}</td>
                                                <td class="muted">{r.season_opr.and_then(|o| o.world_rank).map(|w| format!("#{w}"))}</td>
                                                {any_event_opr.then(|| view! { <td>{r.event_opr.map(|o| f1(o.tot))}</td> })}
                                                {any_scouting.then(|| if scouted {
                                                    view! {
                                                        <td>{r.scouted}</td>
                                                        <td class="num-strong" data-testid=format!("epa-{n}")>{r.epa.map(f1)}</td>
                                                        <td>{r.floor.map(|fl| format!("{}–{}", f1(fl), f1(r.ceiling.unwrap_or(fl))))}</td>
                                                        <td>{r.auto_epa.map(f1)}</td>
                                                        <td>{r.accuracy.map(pct)}</td>
                                                        {any_cycle.then(|| view! { <td>{r.cycle_median.map(|c| format!("{} s", f1(c)))}</td> })}
                                                        <td>{r.reliability.map(pct)}</td>
                                                        <td>{sparkline(&pts)}</td>
                                                    }.into_any()
                                                } else {
                                                    view! { <td class="no-scout" colspan=scout_cols + 1>"Sin scouting"</td> }.into_any()
                                                })}
                                                <td>{has_pit(n).then(|| view! { <span class="chip ok small-chip">"Pit"</span> })}</td>
                                            </tr>
                                        }
                                    }).collect_view()
                                }}
                            </tbody>
                        </table>
                        </div>
                        <p class="muted small glossary">"Tier: lugar en el evento por EPA (con ≥ 2 matches scouteados) o por OPR de temporada; 10 % S, 25 % A, 35 % B, resto C. Pick: etiqueta del picklist. EPA = puntos por robot con nuestro scouting (cada pelota en la CELL vale 2.5)."</p>
                    </section>
                }.into_any()
            }
        }}
    }
}
