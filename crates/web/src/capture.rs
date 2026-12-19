//! Match capture: record list and the editor (header, shot pad, phase fields).

use leptos::prelude::*;
use leptos::task::spawn_local;
use scouting_core::records::{new_match_record, Alliance, Piece, Shot, ShotPhase};
use scouting_core::schema::{schema, Field};
use scouting_core::score::robot_points;
use scouting_core::shots::{apply_shots, undo_last_shot, DEFAULT_BURST_GAP_MS};
use scouting_core::validate::missing_required;
use scouting_core::MatchRecord;
use serde_json::Value;

use crate::browser::{confirm, iso_now, now_ms, uuid};
use crate::fields::FieldInput;
use crate::icons::icon;
use crate::state::{save_match, state};

/// Counters replaced by the shot pad (derived from the shot log).
const SHOT_DERIVED: [&str; 7] = [
    "auto_shots_attempted", "auto_pollen_in_cell", "auto_nectar_in_cell",
    "teleop_shots_attempted", "teleop_pollen_in_cell", "teleop_nectar_in_cell", "teleop_cycle_times_s",
];

fn field(key: &str) -> Field {
    schema().match_fields.iter().find(|f| f.key == key).cloned().expect("schema field")
}

fn alliance_label(a: Option<Alliance>) -> &'static str {
    match a {
        Some(Alliance::Red) => "Roja",
        Some(Alliance::Blue) => "Azul",
        None => "¿alianza?",
    }
}

#[component]
pub fn CaptureView() -> impl IntoView {
    let s = state();
    let editing: RwSignal<Option<String>> = RwSignal::new(None);
    let rec: RwSignal<MatchRecord> = RwSignal::new(new_match_record("", "", String::new(), 0.0));

    let open_new = move |scout: String| {
        let r = new_match_record(&s.settings.get_untracked().event_code, &scout, uuid(), now_ms());
        rec.set(r.clone());
        editing.set(Some(r.record_id.clone()));
        spawn_local(async move { save_match(s, &r).await });
    };

    view! {
        {move || match editing.get() {
            Some(_) => view! { <Editor rec=rec on_close=Callback::new(move |_| editing.set(None))
                on_next=Callback::new(move |_| open_new({ let n = rec.get_untracked().scout_name; if n.is_empty() { s.settings.get_untracked().scout_name } else { n } })) /> }.into_any(),
            None => {
                let code = s.settings.get_untracked().event_code;
                let mine = move || {
                    let code = s.settings.get().event_code;
                    let mut v: Vec<MatchRecord> = s.records.get().into_iter().filter(|r| r.event_code == code).collect();
                    v.reverse();
                    v
                };
                view! {
                    <section class="view">
                        <div class="toolbar">
                            <h2>"Captura de match · " {code}</h2>
                            <button type="button" class="primary" data-testid="new-record"
                                on:click=move |_| open_new(s.settings.get_untracked().scout_name)>"+ Nuevo registro"</button>
                        </div>
                        {move || mine().is_empty().then(|| view! {
                            <div class="empty" data-testid="empty-records">
                                {icon("match")}
                                <h3>"Todavía no hay registros en este dispositivo"</h3>
                                <p>"Toca " <b>"+ Nuevo registro"</b> " para scoutear el siguiente match. Se guarda en este iPad aunque no haya red."</p>
                            </div>
                        })}
                        <ul class="record-list" data-testid="record-list">
                            {move || mine().into_iter().map(|r| {
                                let missing = missing_required(&r).len();
                                let id = r.record_id.clone();
                                let id2 = id.clone();
                                let r2 = r.clone();
                                let label = format!("{} · {}", r.match_label, r.team_number.map(|n| n.to_string()).unwrap_or_default());
                                let cls = match r.alliance { Some(Alliance::Red) => "red", Some(Alliance::Blue) => "blue", None => "" };
                                view! {
                                    <li data-testid="record-item" class=cls>
                                        <span class="rl-main">
                                            <span class="rl-match">{if r.match_label.is_empty() { "¿match?".to_string() } else { r.match_label.clone() }}</span>
                                            <span class="rl-team">{r.team_number.map(|n| n.to_string()).unwrap_or_else(|| "¿equipo?".into())}</span>
                                            <span class=format!("rl-alliance {cls}")>{alliance_label(r.alliance)}</span>
                                            <span class="rl-pts">{format!("{:.1} pts", robot_points(&r).total)}</span>
                                            <span class="rl-scout muted small">{r.scout_name.clone()}</span>
                                        </span>
                                        <span class={if missing > 0 { "chip warn" } else { "chip ok" }}>
                                            {icon(if missing > 0 { "alert" } else { "check" })}
                                            {if missing > 0 { format!("Falta completar ({missing})") } else { "Completo".into() }}
                                        </span>
                                        <button type="button" on:click=move |_| { rec.set(r2.clone()); editing.set(Some(id.clone())); }>"Editar"</button>
                                        <button type="button" class="danger" on:click=move |_| {
                                            if confirm(&format!("¿Borrar el registro {label}? No se puede deshacer.")) {
                                                let id = id2.clone();
                                                spawn_local(async move {
                                                    let _ = crate::db::delete_match(&id).await;
                                                    crate::state::reload(s).await;
                                                });
                                            }
                                        }>"Borrar"</button>
                                    </li>
                                }
                            }).collect_view()}
                        </ul>
                    </section>
                }.into_any()
            }
        }}
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Auto,
    Teleop,
    Endgame,
}

impl Phase {
    fn title(self) -> &'static str {
        match self {
            Phase::Auto => "AUTO · 30 s",
            Phase::Teleop => "TELEOP · 2:00",
            Phase::Endgame => "ENDGAME",
        }
    }
    fn from_id(id: &str) -> Option<Phase> {
        match id {
            "auto" => Some(Phase::Auto),
            "teleop" => Some(Phase::Teleop),
            "endgame" => Some(Phase::Endgame),
            _ => None,
        }
    }
    fn id(self) -> &'static str {
        match self {
            Phase::Auto => "auto",
            Phase::Teleop => "teleop",
            Phase::Endgame => "endgame",
        }
    }
}

#[component]
fn Editor(rec: RwSignal<MatchRecord>, on_close: Callback<()>, on_next: Callback<()>) -> impl IntoView {
    let s = state();
    let phase = RwSignal::new(Phase::Auto);

    let commit = move |mut r: MatchRecord| {
        r.updated_at = iso_now();
        rec.set(r.clone());
        spawn_local(async move { save_match(s, &r).await });
    };
    let value_of = move |key: &'static str| Signal::derive(move || rec.with(|r| serde_json::to_value(r).ok().and_then(|v| v.get(key).cloned()).unwrap_or(Value::Null)));
    let set_key = move |key: String, v: Value| {
        let mut j = serde_json::to_value(rec.get_untracked()).expect("record");
        j[key] = v;
        if let Ok(r) = serde_json::from_value::<MatchRecord>(j) {
            commit(r);
        }
    };
    let shot = move |p: ShotPhase, made: bool, piece: Option<Piece>| {
        let mut r = rec.get_untracked();
        r.shots.push(Shot { t: now_ms(), phase: p, made, piece });
        commit(apply_shots(&r, DEFAULT_BURST_GAP_MS));
    };
    let undo = move |p: ShotPhase| {
        let mut r = rec.get_untracked();
        r.shots = undo_last_shot(&r.shots, p);
        commit(apply_shots(&r, DEFAULT_BURST_GAP_MS));
    };

    let missing = Memo::new(move |_| rec.with(missing_required));
    let pts = Memo::new(move |_| rec.with(robot_points));
    let alliance_teams = Memo::new(move |_| {
        let (label, alliance) = rec.with(|r| (r.match_label.clone(), r.alliance));
        s.event.with(|ev| {
            let m = ev.as_ref()?.matches.iter().find(|m| m.label == label)?;
            Some(match alliance? { Alliance::Red => m.red.clone(), Alliance::Blue => m.blue.clone() })
        })
        .unwrap_or_default()
    });
    let team_name = move || {
        let n = rec.with(|r| r.team_number);
        s.event.with(|ev| ev.as_ref().and_then(|e| e.teams.iter().find(|t| Some(t.team_number) == n).map(|t| t.name.clone())))
    };

    let alliance_field = field("alliance");

    // A "missing" chip opens the field's phase, scrolls to it and flashes it.
    let go_to = move |label: &str| {
        let Some(f) = schema().match_fields.iter().find(|f| f.required && f.label == label).cloned() else { return };
        if let Some(p) = f.phase.as_deref().and_then(Phase::from_id) {
            phase.set(p);
        }
        spawn_local(async move {
            crate::browser::sleep_ms(30).await;
            let doc = crate::browser::document();
            let el = doc.query_selector(&format!(".key-{}", f.key)).ok().flatten();
            if let Some(el) = el {
                el.scroll_into_view();
                let base = el.class_name().replace(" flash", "");
                el.set_class_name(&format!("{base} flash"));
                crate::browser::sleep_ms(1300).await;
                el.set_class_name(&base);
            }
        });
    };

    view! {
        <section class="view editor" data-testid="editor">
            <div class="header-row editor-head">
                <label class="field key-match_label">
                    <span class="field-label">"Match"<span class="req">" *"</span></span>
                    <input data-testid="f-match_label" list="match-labels" placeholder="Q12"
                        prop:value=move || rec.with(|r| r.match_label.clone())
                        on:input=move |ev| set_key("match_label".into(), Value::from(event_target_value(&ev).to_uppercase().trim().to_string())) />
                    <datalist id="match-labels">
                        {move || s.event.with(|ev| ev.as_ref().map(|e| e.matches.iter().map(|m| view! { <option value=m.label.clone()></option> }).collect_view()))}
                    </datalist>
                </label>
                <FieldInput field=alliance_field value=value_of("alliance") on_change=Callback::new(move |v| set_key("alliance".into(), v)) />
                <div class="field key-team_number" role="group" aria-labelledby="team-label">
                    <span class="field-label" id="team-label">"Equipo"<span class="req">" *"</span></span>
                    {move || {
                        let teams = alliance_teams.get();
                        (!teams.is_empty()).then(|| view! {
                            <div class="choice" data-testid="team-from-schedule">
                                {teams.into_iter().map(|n| view! {
                                    <button type="button" class=move || { if rec.with(|r| r.team_number) == Some(n) { "opt on" } else { "opt" } }
                                        on:click=move |_| set_key("team_number".into(), Value::from(n))>{n}</button>
                                }).collect_view()}
                            </div>
                        })
                    }}
                    <input data-testid="f-team_number" aria-labelledby="team-label" inputmode="numeric" list="event-teams"
                        prop:value=move || rec.with(|r| r.team_number.map(|n| n.to_string()).unwrap_or_default())
                        on:input=move |ev| {
                            let t = event_target_value(&ev);
                            let v = t.trim().parse::<u32>().map(Value::from).unwrap_or(Value::Null);
                            set_key("team_number".into(), v);
                        } />
                    <datalist id="event-teams">
                        {move || s.event.with(|ev| ev.as_ref().map(|e| e.teams.iter().map(|t| view! { <option value=t.team_number.to_string()>{t.name.clone()}</option> }).collect_view()))}
                    </datalist>
                    {move || team_name().map(|n| view! { <span class="help">{n}</span> })}
                </div>
                <label class="field key-scout_name">
                    <span class="field-label">"Scout"<span class="req">" *"</span></span>
                    <input data-testid="f-scout_name" prop:value=move || rec.with(|r| r.scout_name.clone())
                        on:input=move |ev| set_key("scout_name".into(), Value::from(event_target_value(&ev))) />
                </label>
            </div>

            <nav class="phase-tabs">
                {[(Phase::Auto, "AUTO"), (Phase::Teleop, "TELEOP"), (Phase::Endgame, "ENDGAME")].map(|(p, label)| view! {
                    <button type="button" data-testid=format!("phase-{}", p.id()) class=move || { if phase.get() == p { "on" } else { "" } }
                        on:click=move |_| phase.set(p)>{label}</button>
                }).into_iter().collect_view()}
                <span class="pts" data-testid="points">
                    {move || { let p = pts.get(); view! { <b>{format!("{:.1} pts", p.total)}</b> {format!(" (AUTO {:.1} · TELEOP {:.1} · END {:.1})", p.auto, p.teleop, p.endgame)} } }}
                </span>
            </nav>

            <div class="phase-body">
                {move || {
                    let p = phase.get();
                    let pad = match p {
                        Phase::Auto => Some(ShotPhase::Auto),
                        Phase::Teleop => Some(ShotPhase::Teleop),
                        Phase::Endgame => None,
                    };
                    let fields: Vec<Field> = schema().match_fields.iter()
                        .filter(|f| f.key != "schema_version" && f.key != "record_id" && f.phase.as_deref() == Some(p.id()) && !SHOT_DERIVED.contains(&f.key.as_str()))
                        .cloned().collect();
                    let input = move |f: Field| {
                        let key = f.key.clone();
                        let k2 = key.clone();
                        let val = Signal::derive(move || rec.with(|r| serde_json::to_value(r).ok().and_then(|v| v.get(&k2).cloned()).unwrap_or(Value::Null)));
                        view! { <FieldInput field=f value=val on_change=Callback::new(move |v| set_key(key.clone(), v)) /> }
                    };
                    let (counters, rest): (Vec<Field>, Vec<Field>) = fields.into_iter().partition(|f| f.kind == "int");
                    let phase_pts = move || { let x = pts.get(); match p { Phase::Auto => x.auto, Phase::Teleop => x.teleop, Phase::Endgame => x.endgame } };
                    view! {
                        <div class="phase-head">
                            <span class="phase-name">{p.title()}</span>
                            <span class="phase-pts">{move || format!("{:.1} pts", phase_pts())}</span>
                        </div>
                        {pad.map(|sp| view! {
                            <p class="label-caps">"Tiros a la CELL"</p>
                            <ShotPad rec=rec phase=sp on_shot=Callback::new(move |(m, pc)| shot(sp, m, pc)) on_undo=Callback::new(move |_| undo(sp)) />
                        })}
                        {(!counters.is_empty()).then(|| view! {
                            <p class="label-caps">"Contadores"</p>
                            <div class="phase-fields counters">{counters.into_iter().map(input).collect_view()}</div>
                        })}
                        {(!rest.is_empty()).then(|| view! {
                            <p class="label-caps">"Detalles"</p>
                            <div class="phase-fields">{rest.into_iter().map(input).collect_view()}</div>
                        })}
                    }
                }}
            </div>

            <footer class="editor-foot">
                <div class="missing-box" data-testid="missing">
                    {move || {
                        let m = missing.get();
                        if m.is_empty() {
                            view! { <span class="badge ok">{icon("check")}"Completo · guardado en este iPad"</span> }.into_any()
                        } else {
                            view! {
                                <span class="badge warn">{icon("alert")}{format!("Falta completar ({}):", m.len())}</span>
                                {m.into_iter().map(|label| {
                                    let l2 = label.clone();
                                    view! { <button type="button" class="chip warn" data-testid="missing-chip" on:click=move |_| go_to(&l2)>{label}</button> }
                                }).collect_view()}
                            }.into_any()
                        }
                    }}
                </div>
                <button type="button" data-testid="close-editor" on:click=move |_| on_close.run(())>"Volver a la lista"</button>
                <button type="button" class="primary" data-testid="next-record" disabled=move || !missing.get().is_empty()
                    on:click=move |_| on_next.run(())>"Guardar y siguiente"</button>
            </footer>
        </section>
    }
}

#[component]
fn ShotPad(rec: RwSignal<MatchRecord>, phase: ShotPhase, on_shot: Callback<(bool, Option<Piece>)>, on_undo: Callback<()>) -> impl IntoView {
    let p = if phase == ShotPhase::Auto { "auto" } else { "teleop" };
    let stats = move || {
        rec.with(|r| {
            let (att, pol, nec) = if phase == ShotPhase::Auto {
                (r.auto_shots_attempted, r.auto_pollen_in_cell, r.auto_nectar_in_cell)
            } else {
                (r.teleop_shots_attempted, r.teleop_pollen_in_cell, r.teleop_nectar_in_cell)
            };
            let made = pol + nec;
            let acc = if att > 0 { format!("{} %", (100.0 * f64::from(made) / f64::from(att)).round()) } else { "—".into() };
            let cycles = if r.teleop_cycle_times_s.is_empty() {
                "—".to_string()
            } else {
                r.teleop_cycle_times_s.iter().map(|c| if c.fract() == 0.0 { format!("{}", *c as i64) } else { c.to_string() }).collect::<Vec<_>>().join(" s, ") + " s"
            };
            (att, made, pol, nec, acc, cycles)
        })
    };
    view! {
        <div class="shotpad" data-testid=format!("shotpad-{p}")>
            <div class="shot-buttons">
                <button type="button" class="shot miss" data-testid=format!("shot-{p}-miss") on:click=move |_| on_shot.run((false, None))>"Falló"</button>
                <button type="button" class="shot pollen" data-testid=format!("shot-{p}-pollen") on:click=move |_| on_shot.run((true, Some(Piece::Pollen)))>"POLLEN dentro"</button>
                <button type="button" class="shot nectar" data-testid=format!("shot-{p}-nectar") on:click=move |_| on_shot.run((true, Some(Piece::Nectar)))>"NECTAR dentro"</button>
                <button type="button" class="shot undo" data-testid=format!("shot-{p}-undo") on:click=move |_| on_undo.run(())>"Deshacer"</button>
            </div>
            <div class="shot-stats" data-testid=format!("shot-{p}-stats")>
                {move || {
                    let (att, made, pol, nec, acc, cycles) = stats();
                    view! {
                        <span>"Intentados " <b>{att}</b></span>
                        <span>" · Dentro " <b>{made}</b> {format!(" (POLLEN {pol}, NECTAR {nec})")}</span>
                        <span>" · Acierto " <b>{acc}</b></span>
                        {(phase == ShotPhase::Teleop).then(|| view! { <span>" · Ciclos " <b>{cycles}</b></span> })}
                    }
                }}
            </div>
        </div>
    }
}
