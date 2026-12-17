//! Picklist for alliance selection: one per event, shared with the team.

use leptos::prelude::*;
use leptos::task::spawn_local;
use scouting_core::analysis::team_summaries;
use scouting_core::picklist::{Picklist, Tag};
use scouting_core::sync::{Change, Kind};

use crate::browser::iso_now;
use crate::state::state;
use crate::sync;

fn f1(v: Option<f64>) -> String {
    v.map(|v| format!("{v:.1}")).unwrap_or_else(|| "—".into())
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
                <h2>"Picklist · " {move || code.get()}</h2>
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
                        let avail = p.available_rank(t).map(|r| format!("#{r}")).unwrap_or_else(|| "—".into());
                        let tag = e.tag;
                        let picked = e.picked;
                        view! {
                            <li class=if picked { "pick-row picked" } else { "pick-row" } data-testid=format!("pick-{t}")>
                                <span class="pick-rank">{i + 1}</span>
                                <div class="pick-team"><b>{t}</b><span class="muted small">{name}</span></div>
                                <div class="pick-stat"><span class="muted small">"OPR"</span>{f1(sm.as_ref().and_then(|x| x.season_opr.as_ref().map(|o| o.tot)))}</div>
                                <div class="pick-stat"><span class="muted small">"EPA"</span>{f1(sm.as_ref().and_then(|x| x.epa))}</div>
                                <div class="pick-stat"><span class="muted small">"Conf."</span>{sm.as_ref().and_then(|x| x.reliability).map(|r| format!("{:.0} %", r * 100.0)).unwrap_or_else(|| "—".into())}</div>
                                <div class="pick-stat"><span class="muted small">"Disp."</span>{avail}</div>
                                <select data-testid=format!("pick-tag-{t}") aria-label=format!("Etiqueta de {t}") on:change=move |ev| {
                                    let v = event_target_value(&ev);
                                    let tag = Tag::ALL.into_iter().find(|x| x.label() == v).unwrap_or_default();
                                    save(Box::new(move |p| if let Some(e) = p.entry_mut(t) { e.tag = tag }));
                                }>
                                    {Tag::ALL.map(|x| view! { <option value=x.label() selected=x == tag>{x.label()}</option> }).into_iter().collect_view()}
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
