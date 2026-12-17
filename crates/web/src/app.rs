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
use crate::{browser, db};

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

const TABS: [(Tab, &str, &str); 7] = [
    (Tab::Capture, "capture", "Match"),
    (Tab::Board, "board", "Board"),
    (Tab::Pit, "pit", "Pit"),
    (Tab::Transfer, "transfer", "Pasar datos"),
    (Tab::Analysis, "analysis", "Análisis"),
    (Tab::Picklist, "picklist", "Picklist"),
    (Tab::Settings, "settings", "Ajustes"),
];

#[component]
pub fn App() -> impl IntoView {
    let s = AppState::new();
    provide_context(s);
    let ready = RwSignal::new(false);
    let failed = RwSignal::new(String::new());
    let tab = RwSignal::new(Tab::Capture);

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
                        <span class="brand">{move || format!("HighAltitude {} · Scouting", s.settings.get().team_number)}</span>
                        <nav class="tabs">
                            {TABS.map(|(t, id, label)| view! {
                                <button type="button" data-testid=format!("tab-{id}") class=move || { if tab.get() == t { "on" } else { "" } } on:click=move |_| tab.set(t)>
                                    {label}
                                    {move || (t == Tab::Transfer && s.unexported.get() > 0).then(|| view! { <span class="dot">{s.unexported.get()}</span> })}
                                </button>
                            }).into_iter().collect_view()}
                        </nav>
                        <span class=move || s.sync.with(|x| x.class()) data-testid="sync-status">{move || s.sync.with(|x| x.label())}</span>
                        <span class=move || { if s.online.get() { "net on" } else { "net off" } } data-testid="net">
                            {move || if s.online.get() { "En línea" } else { "Sin red" }}
                        </span>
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
