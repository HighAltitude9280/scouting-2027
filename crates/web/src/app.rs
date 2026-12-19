//! App shell: top bar with tabs, network indicator and the current view.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::analysis::AnalysisView;
use crate::board::BoardView;
use crate::picklist::PicklistView;
use crate::capture::CaptureView;
use crate::pit::PitView;
use crate::settings::SettingsView;
use crate::state::{self, AppState};
use crate::transfer::TransferView;
use crate::icons::icon;
use crate::{browser, db};
use scouting_core::ftcscout::Source;

/// Our next unplayed match in the schedule: (label, we are red).
fn next_match(s: AppState) -> Option<(String, bool)> {
    let us = s.settings.get().team_number;
    s.event.with(|e| {
        let m = e.as_ref()?.matches.iter().filter(|m| !m.played && (m.red.contains(&us) || m.blue.contains(&us))).min_by_key(|m| m.order)?;
        Some((m.label.clone(), m.red.contains(&us)))
    })
}

/// Our season world rank from FTCScout, if known.
fn world_rank(s: AppState) -> Option<u32> {
    let us = s.settings.get().team_number;
    s.event.with(|e| e.as_ref()?.teams.iter().find(|t| t.team_number == us)?.season_opr.as_ref()?.world_rank)
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Capture,
    Pit,
    Transfer,
    Board,
    Analysis,
    Picklist,
    Settings,
}

/// (tab, test id, label, icon)
const TABS: [(Tab, &str, &str, &str); 7] = [
    (Tab::Capture, "capture", "Match", "match"),
    (Tab::Board, "board", "Board", "board"),
    (Tab::Pit, "pit", "Pit", "pit"),
    (Tab::Transfer, "transfer", "Pasar datos", "transfer"),
    (Tab::Analysis, "analysis", "Análisis", "analysis"),
    (Tab::Picklist, "picklist", "Picklist", "picklist"),
    (Tab::Settings, "settings", "Ajustes", "settings"),
];

#[component]
pub fn App() -> impl IntoView {
    let s = AppState::new();
    provide_context(s);
    let ready = RwSignal::new(false);
    let failed = RwSignal::new(String::new());
    let tab = RwSignal::new(Tab::Capture);
    Effect::new(move |_| {
        if s.open_board.with(Option::is_some) {
            tab.set(Tab::Board);
        }
    });

    spawn_local(async move {
        if let Err(e) = db::open().await {
            failed.set(e);
            return;
        }
        state::load_settings(s).await;
        s.sync_cfg.set(crate::sync::config().await);
        let code = s.settings.get_untracked().event_code;
        state::load_initial_event(s, &code).await;
        state::reload(s).await;
        ready.set(true);
        crate::perf::watch_taps();
        crate::browser::sleep_ms(0).await;
        crate::perf::mark_open();
        crate::sync::start(s);
        if browser::online() {
            state::refresh_event(s, code).await;
        }
    });

    let _on = window_event_listener(leptos::ev::online, move |_| s.online.set(true));
    let _off = window_event_listener(leptos::ev::offline, move |_| s.online.set(false));

    view! {
        <main class="app">
            {move || if !failed.get().is_empty() {
                view! { <p class="message">{format!("No se pudo abrir el almacenamiento: {}", failed.get())}</p> }.into_any()
            } else if !ready.get() {
                view! { <p class="muted">"Cargando…"</p> }.into_any()
            } else {
                view! {
                    <header class="topbar">
                        <span class="brand" title="HighAltitude · Scouting">
                            <span class="brand-mark">"HA"</span>
                            <span class="brand-text"><b>{move || s.settings.get().team_number}</b><small>"Scouting"</small></span>
                        </span>
                        <nav class="tabs" aria-label="Secciones">
                            {TABS.map(|(t, id, label, ico)| view! {
                                <button type="button" data-testid=format!("tab-{id}") aria-current=move || (tab.get() == t).then_some("page")
                                    class=move || { if tab.get() == t { "tab on" } else { "tab" } } on:click=move |_| tab.set(t)>
                                    {icon(ico)}
                                    <span class="tab-label">{label}</span>
                                    <span class="tab-short">{if id == "transfer" { "Pasar" } else { label }}</span>
                                    {move || (t == Tab::Transfer && s.unexported.get() > 0).then(|| view! { <span class="dot">{s.unexported.get()}</span> })}
                                </button>
                            }).into_iter().collect_view()}
                        </nav>
                        <div class="context">
                            <span class="ctx event" title="Evento">
                                <i class=move || s.event.with(|e| match e.as_ref().map(|e| &e.source) { Some(Source::Live) => "led ok", Some(_) => "led warn", None => "led" })></i>
                                {move || s.settings.get().event_code}
                            </span>
                            {move || next_match(s).map(|(label, red)| view! {
                                <span class="ctx" data-testid="ctx-next" title="Nuestro siguiente partido">
                                    {icon("calendar")} <span class="ctx-k">"Próx."</span>
                                    <b class=if red { "red" } else { "blue" }>{label}</b>
                                </span>
                            })}
                            {move || world_rank(s).map(|r| view! {
                                <span class="ctx" title="Rank mundial de temporada (FTCScout)">
                                    {icon("trophy")} <span class="ctx-k">"Mundial"</span> <b>{format!("#{r}")}</b>
                                </span>
                            })}
                            <span class=move || s.sync.with(|x| x.class()) data-testid="sync-status" title=move || s.sync.with(|x| x.label())>{icon("cloud")}<span class="ctx-v">{move || s.sync.with(|x| x.label())}</span></span>
                            <span class=move || { if s.online.get() { "net on" } else { "net off" } } data-testid="net">
                                {move || icon(if s.online.get() { "wifi" } else { "wifi-off" })}
                                <span class="ctx-v">{move || if s.online.get() { "En línea" } else { "Sin red" }}</span>
                            </span>
                        </div>
                    </header>
                    {move || match tab.get() {
                        Tab::Capture => view! { <CaptureView /> }.into_any(),
                        Tab::Pit => view! { <PitView /> }.into_any(),
                        Tab::Transfer => view! { <TransferView /> }.into_any(),
                        Tab::Board => view! { <BoardView /> }.into_any(),
                        Tab::Analysis => view! { <AnalysisView /> }.into_any(),
                        Tab::Picklist => view! { <PicklistView /> }.into_any(),
                        Tab::Settings => view! { <SettingsView /> }.into_any(),
                    }}
                }.into_any()
            }}
        </main>
    }
}
