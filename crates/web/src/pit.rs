//! Pit scouting: one record per team, with photos.

use leptos::prelude::*;
use leptos::task::spawn_local;
use scouting_core::records::new_pit_record;
use scouting_core::schema::{schema, Field};
use scouting_core::PitRecord;
use serde_json::Value;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

use crate::browser::{downscale, iso_now, now_ms};
use crate::fields::FieldInput;
use crate::state::{save_pit, state};

#[component]
pub fn PitView() -> impl IntoView {
    let s = state();
    let open = RwSignal::new(false);
    let rec: RwSignal<PitRecord> = RwSignal::new(new_pit_record("", "", 0.0));

    let open_team = move |team: Option<u32>| {
        let code = s.settings.get_untracked().event_code;
        let existing = s.pits.get_untracked().into_iter().find(|p| p.event_code == code && p.team_number == team);
        let name = s.event.with_untracked(|ev| ev.as_ref().and_then(|e| e.teams.iter().find(|t| Some(t.team_number) == team).map(|t| t.name.clone()))).unwrap_or_default();
        rec.set(existing.unwrap_or_else(|| PitRecord { team_number: team, team_name: name, ..new_pit_record(&code, &s.settings.get_untracked().scout_name, now_ms()) }));
        open.set(true);
    };

    view! {
        {move || if open.get() {
            view! { <PitEditor rec=rec on_close=Callback::new(move |_| open.set(false)) /> }.into_any()
        } else {
            let code = s.settings.get_untracked().event_code;
            view! {
                <section class="view">
                    <div class="toolbar">
                        <h2>"Pit · " {code.clone()}</h2>
                        <button type="button" class="primary" data-testid="pit-new" on:click=move |_| open_team(None)>"+ Otro equipo"</button>
                    </div>
                    <div class="team-grid" data-testid="pit-teams">
                        {move || {
                            let code = s.settings.get().event_code;
                            let mine: Vec<PitRecord> = s.pits.get().into_iter().filter(|p| p.event_code == code).collect();
                            let teams = s.event.get().map(|e| e.teams).unwrap_or_default();
                            let listed = teams.iter().map(|t| {
                                let n = t.team_number;
                                let done = mine.iter().any(|p| p.team_number == Some(n));
                                view! {
                                    <button type="button" class={ if done { "team-card done" } else { "team-card" } } on:click=move |_| open_team(Some(n))>
                                        <b>{n}</b><span>{t.name.clone()}</span>
                                        <span class="badge">{if done { "Con pit" } else { "Sin pit" }}</span>
                                    </button>
                                }
                            }).collect_view();
                            let extra = mine.iter().filter(|p| !teams.iter().any(|t| Some(t.team_number) == p.team_number)).map(|p| {
                                let n = p.team_number;
                                view! {
                                    <button type="button" class="team-card done" on:click=move |_| open_team(n)>
                                        <b>{n.map(|n| n.to_string()).unwrap_or_default()}</b><span>{p.team_name.clone()}</span>
                                        <span class="badge">"Con pit"</span>
                                    </button>
                                }
                            }).collect_view();
                            view! { {listed}{extra} }
                        }}
                    </div>
                </section>
            }.into_any()
        }}
    }
}

#[component]
fn PitEditor(rec: RwSignal<PitRecord>, on_close: Callback<()>) -> impl IntoView {
    let s = state();
    let error = RwSignal::new(String::new());
    let commit = move |mut p: PitRecord| {
        p.updated_at = iso_now();
        rec.set(p.clone());
        if p.team_number.is_some() {
            spawn_local(async move { save_pit(s, &p).await });
        }
    };
    let set_key = move |key: String, v: Value| {
        let mut j = serde_json::to_value(rec.get_untracked()).expect("record");
        j[key] = v;
        if let Ok(p) = serde_json::from_value::<PitRecord>(j) {
            commit(p);
        }
    };
    let fields: Vec<Field> = schema().pit_fields.iter().filter(|f| !["schema_version", "event_code", "photo_files"].contains(&f.key.as_str())).cloned().collect();
    let add_photos = move |ev: leptos::ev::Event| {
        let input: HtmlInputElement = ev.target().unwrap().unchecked_into();
        let Some(files) = input.files() else { return };
        let list: Vec<web_sys::File> = (0..files.length()).filter_map(|i| files.get(i)).collect();
        error.set(String::new());
        spawn_local(async move {
            let mut p = rec.get_untracked();
            for f in list {
                match downscale(&f, 1280.0).await {
                    Ok(url) => {
                        let name = format!("{}-{}-{}-{}.jpg", p.event_code, p.team_number.map(|n| n.to_string()).unwrap_or("x".into()), now_ms() as u64, p.photo_files.len() + 1);
                        p.photos.insert(name.clone(), url);
                        p.photo_files.push(name);
                    }
                    Err(err) => error.set(err),
                }
            }
            commit(p);
        });
    };
    view! {
        <section class="view editor" data-testid="pit-editor">
            <div class="toolbar">
                <h2>{move || rec.with(|p| format!("Pit · {} {}", p.team_number.map(|n| n.to_string()).unwrap_or("equipo nuevo".into()), p.team_name))}</h2>
                <button type="button" data-testid="pit-close" on:click=move |_| on_close.run(())>"Volver"</button>
            </div>
            {move || rec.with(|p| p.team_number.is_none()).then(|| view! { <p class="badge warn">"Escribe el número de equipo para que se guarde."</p> })}
            <div class="phase-fields pit">
                {fields.into_iter().map(|f| {
                    let key = f.key.clone();
                    let k2 = key.clone();
                    let val = Signal::derive(move || rec.with(|p| serde_json::to_value(p).ok().and_then(|v| v.get(&k2).cloned()).unwrap_or(Value::Null)));
                    view! { <FieldInput field=f value=val on_change=Callback::new(move |v| set_key(key.clone(), v)) /> }
                }).collect_view()}
            </div>
            <div class="photos">
                <label class="primary file-btn">
                    "Tomar o elegir foto"
                    <input data-testid="pit-photo" type="file" accept="image/*" multiple hidden on:change=add_photos />
                </label>
                {move || (!error.get().is_empty()).then(|| view! { <span class="badge warn">{error.get()}</span> })}
                <div class="thumbs" data-testid="pit-thumbs">
                    {move || rec.with(|p| p.photo_files.iter().map(|n| view! { <img src=p.photos.get(n).cloned().unwrap_or_default() alt=n.clone() /> }).collect_view())}
                </div>
            </div>
        </section>
    }
}
