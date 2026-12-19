//! Picklist for alliance selection: one per event, shared with the team.

use leptos::prelude::*;
use leptos::task::spawn_local;
use scouting_core::analysis::team_summaries;
use scouting_core::picklist::{Picklist, Tag};
use scouting_core::sync::{Change, Kind};

use crate::analysis::tag_chip;
use crate::browser::iso_now;
use scouting_core::tiers::{tiers, Tier};
use crate::state::state;
use crate::sync;

fn f1(v: Option<f64>) -> Option<String> {
    v.map(|v| format!("{v:.1}"))
}

fn none(text: &'static str) -> impl IntoView {
    view! { <span class="none">{text}</span> }
}

#[component]
pub fn PicklistView() -> impl IntoView {
    let s = state();
    let code = Memo::new(move |_| s.settings.with(|x| x.event_code.clone()));
    let summaries = Memo::new(move |_| {
        let c = code.get();
        let recs: Vec<_> = s.records.with(|r| r.iter().filter(|r| r.event_code == c).cloned().collect());
        s.event.with(|e| e.as_ref().map(|e| team_summaries(&recs, e)).unwrap_or_default())
    });
    let tier_of = Memo::new(move |_| summaries.with(|sm| tiers(sm)));
    let list: RwSignal<Picklist> = RwSignal::new(Picklist::default());
    let saved = RwSignal::new(String::new());

    // Load the saved list (ours or the team's), then add teams it does not have, best OPR first.
    Effect::new(move |_| {
        let c = code.get();
        s.remote_rev.track();
        let mut by_opr: Vec<(u32, f64)> = summaries.with(|sm| sm.iter().map(|x| (x.team_number, x.season_opr.as_ref().map_or(-1.0, |o| o.tot))).collect());
        by_opr.sort_by(|a, b| b.1.total_cmp(&a.1));
        let teams: Vec<u32> = by_opr.into_iter().map(|(t, _)| t).collect();
        spawn_local(async move {
            let stored = sync::shared_one(Kind::Picklist, &c).await.and_then(|ch| serde_json::from_value::<Picklist>(ch.data).ok());
            let base = stored.unwrap_or(Picklist { event_code: c.clone(), ..Default::default() });
            if code.get_untracked() == c {
                list.set(base.with_teams(&teams));
            }
        });
    });

    let save = move |f: Box<dyn FnOnce(&mut Picklist)>| {
        let mut p = list.get_untracked();
        f(&mut p);
        p.updated_at = iso_now();
        list.set(p.clone());
        saved.set("Guardando…".into());
        spawn_local(async move {
            let change = Change { kind: Kind::Picklist, key: p.event_code.clone(), updated_at: p.updated_at.clone(), data: serde_json::to_value(&p).unwrap_or_default() };
            sync::put_shared(s, change).await;
            saved.set("Guardado en este dispositivo".into());
        });
    };

    view! {
        <section class="view picklist">
            <div class="toolbar">
                <div><p class="label-caps">"Selección de alianzas"</p><h2>"Picklist · " {move || code.get()}</h2></div>
                <span class="muted small" data-testid="picklist-saved">{move || saved.get()}</span>
            </div>
            <p class="muted small">"Ordena con ↑ ↓. «Elegido» marca a los que ya tomó otra alianza; «Disp.» es el lugar entre los que quedan (sin EVITAR). Se comparte con el equipo como el board."</p>
            <ol class="pick-list">
                {move || {
                    let p = list.get();
                    let n = p.entries.len();
                    p.entries.iter().enumerate().map(|(i, e)| {
                        let t = e.team;
                        let sm = summaries.with(|x| x.iter().find(|x| x.team_number == t).cloned());
                        let name = sm.as_ref().map(|x| x.name.clone()).unwrap_or_default();
                        let avail = p.available_rank(t).map(|r| format!("#{r}"));
                        let tier = tier_of.with(|v| v.iter().find(|x| x.0 == t).map(|x| (x.1, x.2)));
                        let tag = e.tag;
                        let picked = e.picked;
                        view! {
                            <li class=if picked { "pick-row picked" } else { "pick-row" } data-testid=format!("pick-{t}")>
                                <span class="pick-rank">{i + 1}</span>
                                <div class="pick-team"><b>{t}{tag_chip(tag)}</b><span class="muted small">{name}</span></div>
                                <div class="pick-stat"><span class="muted small">"Tier"</span>{match tier {
                                    Some((tr, x)) => view! { <span class=match tr { Tier::S => "tier s", Tier::A => "tier a", Tier::B => "tier b", Tier::C => "tier c" }>{format!("{} {:.1}", tr.letter(), x)}</span> }.into_any(),
                                    None => none("sin dato").into_any(),
                                }}</div>
                                <div class="pick-stat"><span class="muted small">"OPR"</span>{match f1(sm.as_ref().and_then(|x| x.season_opr.as_ref().map(|o| o.tot))) { Some(v) => v.into_any(), None => none("sin dato").into_any() }}</div>
                                <div class="pick-stat"><span class="muted small">"EPA"</span>{match f1(sm.as_ref().and_then(|x| x.epa)) { Some(v) => v.into_any(), None => none("sin scout").into_any() }}</div>
                                <div class="pick-stat"><span class="muted small">"Disp."</span>{match avail { Some(v) => v.into_any(), None => none("fuera").into_any() }}</div>
                                <select data-testid=format!("pick-tag-{t}") aria-label=format!("Etiqueta de {t}") on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    let tag = Tag::ALL.into_iter().find(|x| x.label() == v).unwrap_or_default();
                                    save(Box::new(move |p| if let Some(e) = p.entry_mut(t) { e.tag = tag }));
                                }>
                                    {Tag::ALL.map(|x| view! { <option value=x.label() selected=x == tag>{if x == Tag::None { "Sin etiqueta" } else { x.label() }}</option> }).into_iter().collect_view()}
                                </select>
                                <button type="button" class=if picked { "on" } else { "" } data-testid=format!("pick-picked-{t}")
                                    on:click=move |_| save(Box::new(move |p| if let Some(e) = p.entry_mut(t) { e.picked = !e.picked }))>"Elegido"</button>
                                <button type="button" aria-label=format!("Subir {t}") data-testid=format!("pick-up-{t}") disabled=i == 0
                                    on:click=move |_| save(Box::new(move |p| p.shift(t, -1)))>"↑"</button>
                                <button type="button" aria-label=format!("Bajar {t}") data-testid=format!("pick-down-{t}") disabled=i + 1 == n
                                    on:click=move |_| save(Box::new(move |p| p.shift(t, 1)))>"↓"</button>
                            </li>
                        }
                    }).collect_view()
                }}
            </ol>
        </section>
    }
}
