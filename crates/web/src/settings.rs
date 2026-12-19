//! Settings: scout name, our team, event, and FTCScout refresh.

use leptos::prelude::*;
use leptos::task::spawn_local;
use scouting_core::ftcscout::Source;

use crate::state::{refresh_event, save_settings, state, Settings};
use crate::sync;

fn source_name(s: Source) -> &'static str {
    match s {
        Source::Live => "live",
        Source::Snapshot => "snapshot",
        Source::Cache => "cache",
    }
}

#[component]
pub fn SettingsView() -> impl IntoView {
    let s = state();
    let start = s.settings.get_untracked();
    let scout = RwSignal::new(start.scout_name.clone());
    let team = RwSignal::new(start.team_number);
    let event = RwSignal::new(start.event_code.clone());
    let msg = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let perf_rev = RwSignal::new(0u32);
    let (u0, k0) = s.sync_cfg.get_untracked();
    let url = RwSignal::new(u0);
    let key = RwSignal::new(k0);
    view! {
        <section class="view settings">
            <h2>"Ajustes"</h2>
            <div class="card form">
                <label class="field">
                    <span class="field-label">"Tu nombre (scout)"</span>
                    <input data-testid="set-scout" prop:value=move || scout.get() on:input=move |ev| scout.set(event_target_value(&ev)) />
                </label>
                <label class="field">
                    <span class="field-label">"Nuestro equipo"</span>
                    <input data-testid="set-team" inputmode="numeric" prop:value=move || team.get().to_string()
                        on:input=move |ev| team.set(event_target_value(&ev).trim().parse().unwrap_or(0)) />
                </label>
                <label class="field">
                    <span class="field-label">"Evento (clave FTCScout)"</span>
                    <input data-testid="set-event" prop:value=move || event.get()
                        on:input=move |ev| event.set(event_target_value(&ev).to_uppercase().trim().to_string()) />
                </label>
                <button type="button" class="primary" data-testid="save-settings" on:click=move |_| {
                    let next = Settings { scout_name: scout.get_untracked(), team_number: team.get_untracked(), event_code: event.get_untracked() };
                    spawn_local(async move {
                        save_settings(s, next).await;
                        msg.set("Guardado".into());
                    });
                }>"Guardar"</button>
            </div>
            <div class="card">
                <h3>"Datos de FTCScout"</h3>
                <p data-testid="event-source">
                    {move || s.event.with(|ev| match ev {
                        Some(e) => format!("{} · {} equipos · {} matches · fuente: {} ({})", e.name, e.teams.len(), e.matches.len(), source_name(e.source),
                            e.fetched_at.chars().take(16).collect::<String>().replace('T', " ")),
                        None => "Sin datos".into(),
                    })}
                </p>
                <button type="button" data-testid="refresh-ftcscout" disabled=move || busy.get() on:click=move |_| {
                    busy.set(true);
                    let code = s.settings.get_untracked().event_code;
                    spawn_local(async move {
                        let m = refresh_event(s, code).await;
                        msg.set(m);
                        busy.set(false);
                    });
                }>{move || if busy.get() { "Actualizando…" } else { "Actualizar desde FTCScout" }}</button>
            </div>
            <div class="card form">
                <h3>"Sincronizar con el equipo"</h3>
                <p class="muted small">"Con la clave del equipo, los registros y el board se comparten entre todos los dispositivos de 26333. Sin clave, todo se queda aquí."</p>
                <label class="field">
                    <span class="field-label">"Clave del equipo"</span>
                    <input data-testid="sync-key" type="password" autocomplete="off" prop:value=move || key.get() on:input=move |ev| key.set(event_target_value(&ev)) />
                </label>
                <label class="field">
                    <span class="field-label">"Servidor"</span>
                    <input data-testid="sync-url" inputmode="url" prop:value=move || url.get() on:input=move |ev| url.set(event_target_value(&ev)) />
                </label>
                <button type="button" class="primary" data-testid="save-sync" on:click=move |_| {
                    let (u, k) = (url.get_untracked(), key.get_untracked());
                    spawn_local(async move { msg.set(sync::save_config(s, u, k).await); });
                }>"Guardar y sincronizar"</button>
            </div>
            <div class="card">
                <h3>"Medir velocidad"</h3>
                <p class="muted small">"Usa la app un rato (captura un match y traza en el board) y luego toca «Actualizar». Copia el resultado y mándalo."</p>
                <ul class="perf" data-testid="perf-report">
                    {move || { perf_rev.track(); crate::perf::report().lines.into_iter().map(|(k, v, ok)| view! {
                        <li><span class=match ok { Some(true) => "ok", Some(false) => "bad", None => "muted" }>{match ok { Some(true) => "✅", Some(false) => "❌", None => "·" }}</span>" "{k}": "<b>{v}</b></li>
                    }).collect_view() }}
                </ul>
                <div class="row">
                    <button type="button" data-testid="perf-refresh" on:click=move |_| perf_rev.update(|n| *n += 1)>"Actualizar"</button>
                    <button type="button" data-testid="perf-copy" on:click=move |_| {
                        let text = crate::perf::report_text();
                        let _ = crate::browser::window().navigator().clipboard().write_text(&text);
                        msg.set("Resultado copiado".into());
                    }>"Copiar"</button>
                </div>
            </div>
            {move || (!msg.get().is_empty()).then(|| view! { <p class="message" data-testid="settings-message">{msg.get()}</p> })}
            <p class="muted small">"Los datos se guardan primero en este dispositivo. Exporta el archivo al final de cada bloque de matches (Safari puede borrar datos de sitios que no se usan en días)."</p>
        </section>
    }
}
