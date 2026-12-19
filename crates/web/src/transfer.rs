//! Moving data between devices: file, CSV and QR (show and scan).

use leptos::prelude::*;
use leptos::task::spawn_local;
use scouting_core::codec::{decode_bundle, encode_bundle, encode_pit_qr, encode_record_qr, Bundle, QrAssembler, Scanned, DEFAULT_QR_MAX};
use scouting_core::csv::{matches_from_csv, matches_to_csv, pits_to_csv};
use scouting_core::qr::qr_data_url;
use scouting_core::validate::missing_required;
use scouting_core::{MatchRecord, PitRecord};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, HtmlInputElement, HtmlVideoElement, MediaStream, MediaStreamConstraints};

use crate::browser::{document, download, file_text, iso_now, now_ms, sleep_ms, stamp, uuid, window};
use crate::state::{import, mark_exported, state};

#[component]
pub fn TransferView() -> impl IntoView {
    let s = state();
    let qr_for: RwSignal<Option<MatchRecord>> = RwSignal::new(None);
    let pit_qr_for: RwSignal<Option<PitRecord>> = RwSignal::new(None);
    let scanning = RwSignal::new(false);
    let message = RwSignal::new(String::new());
    let code = move || s.settings.get().event_code;

    let export_file = move |_| {
        let code = s.settings.get_untracked().event_code;
        let matches: Vec<MatchRecord> = s.records.get_untracked().into_iter().filter(|r| r.event_code == code).collect();
        let pits: Vec<_> = s.pits.get_untracked().into_iter().filter(|p| p.event_code == code).collect();
        let (nm, np) = (matches.len(), pits.len());
        let ids = matches.iter().map(|r| r.record_id.clone()).collect();
        download(&format!("scouting-{code}-{}.json", stamp()), &encode_bundle(&Bundle { matches, pits }, &iso_now()), "application/json");
        spawn_local(async move {
            mark_exported(s, ids).await;
            message.set(format!("Exportados {nm} registros de match y {np} de pit."));
        });
    };

    let import_file = move |ev: leptos::ev::Event| {
        let input: HtmlInputElement = ev.target().unwrap().unchecked_into();
        let Some(file) = input.files().and_then(|f| f.get(0)) else { return };
        input.set_value("");
        spawn_local(async move {
            let msg = async {
                let text = file_text(&file).await?;
                if file.name().to_lowercase().ends_with(".csv") {
                    let rows = matches_from_csv(&text, uuid, now_ms()).map_err(|e| e.0)?;
                    Ok::<_, String>(import(s, rows, vec![]).await)
                } else {
                    let b = decode_bundle(&text).map_err(|e| e.0)?;
                    Ok(import(s, b.matches, b.pits).await)
                }
            }
            .await;
            message.set(msg.unwrap_or_else(|e| format!("No se importó: {e}")));
        });
    };

    view! {
        <section class="view">
            <h2>"Pasar datos · " {code}</h2>
            <p class=move || { if s.unexported.get() > 0 { "badge warn" } else { "badge ok" } } data-testid="unexported">
                {move || match s.unexported.get() { 0 => "Todo lo de este iPad ya se exportó".to_string(), n => format!("{n} registros sin exportar en este iPad") }}
            </p>
            {move || (!message.get().is_empty()).then(|| view! { <p class="message" data-testid="transfer-message">{message.get()}</p> })}
            <div class="cols2">
                <div class="card">
                    <h3>"Enviar"</h3>
                    <button type="button" class="primary" data-testid="export-file" on:click=export_file>"Exportar archivo (.json, con fotos)"</button>
                    <button type="button" data-testid="export-csv" on:click=move |_| {
                        let code = s.settings.get_untracked().event_code;
                        let rows: Vec<MatchRecord> = s.records.get_untracked().into_iter().filter(|r| r.event_code == code).collect();
                        download(&format!("scouting-{code}-match-{}.csv", stamp()), &matches_to_csv(&rows), "text/csv");
                    }>"CSV de matches"</button>
                    <button type="button" on:click=move |_| {
                        let code = s.settings.get_untracked().event_code;
                        let rows: Vec<_> = s.pits.get_untracked().into_iter().filter(|p| p.event_code == code).collect();
                        download(&format!("scouting-{code}-pit-{}.csv", stamp()), &pits_to_csv(&rows), "text/csv");
                    }>"CSV de pit"</button>
                    <h4>"QR por registro (sin fotos)"</h4>
                    <ul class="record-list compact">
                        {move || {
                            let code = s.settings.get().event_code;
                            // Every record of the event gets a QR, complete or not: a draft is
                            // better passed on than lost. Incomplete ones say what they lack.
                            s.records.get().into_iter().filter(|r| r.event_code == code).map(|r| {
                                let label = format!("{} · {}", r.match_label, r.team_number.map(|n| n.to_string()).unwrap_or_default());
                                let missing = missing_required(&r);
                                let note = (!missing.is_empty()).then(|| view! {
                                    <span class="muted small" data-testid="qr-incomplete">{format!("Incompleto: falta {}", missing.join(", "))}</span>
                                });
                                view! {
                                    <li><span class="rl-main"><span class="rl-team">{label}</span>{note}</span>
                                    <button type="button" data-testid="show-qr" on:click=move |_| qr_for.set(Some(r.clone()))>"Mostrar QR"</button></li>
                                }
                            }).collect_view()
                        }}
                    </ul>
                    {move || {
                        let code = s.settings.get().event_code;
                        let none = !s.records.get().iter().any(|r| r.event_code == code);
                        none.then(|| view! {
                            <p class="muted small" data-testid="qr-empty">{format!("No hay registros de match de {code} en este iPad. Si capturaste con otro evento, cámbialo en Ajustes.")}</p>
                        })
                    }}
                    <h4>"QR de pit (sin fotos)"</h4>
                    <ul class="record-list compact">
                        {move || {
                            let code = s.settings.get().event_code;
                            s.pits.get().into_iter().filter(|p| p.event_code == code).map(|p| {
                                let label = format!("{} · {}", p.team_number.map(|n| n.to_string()).unwrap_or_default(), p.team_name);
                                let photos = (!p.photo_files.is_empty()).then(|| view! {
                                    <span class="muted small">{format!("{} foto(s): van solo en el archivo", p.photo_files.len())}</span>
                                });
                                view! {
                                    <li><span class="rl-main"><span class="rl-team">{label}</span>{photos}</span>
                                    <button type="button" data-testid="show-pit-qr" on:click=move |_| pit_qr_for.set(Some(p.clone()))>"Mostrar QR"</button></li>
                                }
                            }).collect_view()
                        }}
                    </ul>
                    {move || {
                        let code = s.settings.get().event_code;
                        let none = !s.pits.get().iter().any(|p| p.event_code == code);
                        none.then(|| view! { <p class="muted small" data-testid="pit-qr-empty">{format!("No hay registros de pit de {code} en este iPad.")}</p> })
                    }}
                </div>
                <div class="card">
                    <h3>"Recibir"</h3>
                    <button type="button" class="primary" data-testid="scan-qr" on:click=move |_| scanning.set(true)>"Escanear QR con la cámara"</button>
                    <label class="file-btn">
                        "Importar archivo (.json o .csv de la plantilla)"
                        <input data-testid="import-file" type="file" accept=".json,.csv,application/json,text/csv" hidden on:change=import_file />
                    </label>
                </div>
            </div>
            {move || qr_for.get().map(|r| {
                let title = format!("{} · {}", r.match_label, r.team_number.map(|n| n.to_string()).unwrap_or_default());
                let id = r.record_id.clone();
                view! { <QrModal title=title parts=encode_record_qr(&r, DEFAULT_QR_MAX).unwrap_or_default() on_close=Callback::new(move |_| {
                    qr_for.set(None);
                    let id = id.clone();
                    spawn_local(async move { mark_exported(s, vec![id]).await });
                }) /> }
            })}
            {move || pit_qr_for.get().map(|p| {
                let title = format!("Pit {} · {}", p.team_number.map(|n| n.to_string()).unwrap_or_default(), p.team_name);
                view! { <QrModal title=title parts=encode_pit_qr(&p, DEFAULT_QR_MAX).unwrap_or_default() on_close=Callback::new(move |_| pit_qr_for.set(None)) /> }
            })}
            {move || scanning.get().then(|| view! { <Scanner on_close=Callback::new(move |_| scanning.set(false)) message=message /> })}
        </section>
    }
}

#[component]
fn QrModal(title: String, parts: Vec<String>, on_close: Callback<()>) -> impl IntoView {
    let total = parts.len();
    let i = RwSignal::new(0usize);
    let parts2 = parts.clone();
    view! {
        <div class="modal" role="dialog" data-testid="qr-modal">
            <div class="modal-body">
                <h3>{move || format!("{title} — parte {} de {total}", i.get() + 1)}</h3>
                {move || parts2.get(i.get()).map(|p| view! {
                    <img src=qr_data_url(p, 520).unwrap_or_default() alt=format!("QR parte {}", i.get() + 1) data-testid="qr-image" data-payload=p.clone() width="520" height="520" />
                })}
                <div class="row">
                    <button type="button" disabled=move || i.get() == 0 on:click=move |_| i.update(|x| *x = x.saturating_sub(1))>"Anterior"</button>
                    <button type="button" disabled=move || { i.get() + 1 >= total } on:click=move |_| i.update(|x| *x += 1)>"Siguiente"</button>
                    <button type="button" class="primary" on:click=move |_| on_close.run(())>"Listo"</button>
                </div>
            </div>
        </div>
    }
}

thread_local! {
    static SCAN_GEN: Cell<u32> = const { Cell::new(0) };
    static STREAM: RefCell<Option<MediaStream>> = const { RefCell::new(None) };
}

fn stop_camera() {
    SCAN_GEN.with(|g| g.set(g.get() + 1));
    STREAM.with(|s| {
        if let Some(stream) = s.borrow_mut().take() {
            for t in stream.get_tracks().iter() {
                if let Ok(track) = t.dyn_into::<web_sys::MediaStreamTrack>() {
                    track.stop();
                }
            }
        }
    });
}

/// Reads one frame and returns the QR text in it, if any.
fn read_frame(video: &HtmlVideoElement, canvas: &HtmlCanvasElement) -> Option<String> {
    let (w, h) = (video.video_width(), video.video_height());
    if video.ready_state() < 2 || w == 0 || h == 0 {
        return None;
    }
    canvas.set_width(w);
    canvas.set_height(h);
    let ctx: web_sys::CanvasRenderingContext2d = canvas.get_context("2d").ok()??.unchecked_into();
    ctx.draw_image_with_html_video_element(video, 0.0, 0.0).ok()?;
    let data = ctx.get_image_data(0.0, 0.0, f64::from(w), f64::from(h)).ok()?.data();
    let luma: Vec<u8> = data.chunks_exact(4).map(|p| ((u32::from(p[0]) * 299 + u32::from(p[1]) * 587 + u32::from(p[2]) * 114) / 1000) as u8).collect();
    let mut img = rqrr::PreparedImage::prepare_from_greyscale(w as usize, h as usize, |x, y| luma[y * w as usize + x]);
    img.detect_grids().into_iter().find_map(|g| g.decode().ok().map(|(_, text)| text))
}

#[component]
fn Scanner(on_close: Callback<()>, message: RwSignal<String>) -> impl IntoView {
    let s = state();
    let status = RwSignal::new("Apunta la cámara al QR".to_string());
    let video_ref = NodeRef::<leptos::html::Video>::new();
    let asm = StoredValue::new(QrAssembler::new());
    let seen = StoredValue::new(HashSet::<String>::new());

    let on_text = move |text: String| {
        if seen.with_value(|x| x.contains(&text)) {
            return;
        }
        seen.update_value(|x| {
            x.insert(text.clone());
        });
        let id = text.split('|').nth(1).unwrap_or("").to_string();
        match asm.try_update_value(|a| a.add_any(&text)).unwrap_or(Ok(None)) {
            Ok(Some(Scanned::Match(rec))) => {
                let label = format!("{} · {}", rec.match_label, rec.team_number.map(|n| n.to_string()).unwrap_or_default());
                spawn_local(async move {
                    message.set(import(s, vec![rec], vec![]).await);
                    status.set(format!("Recibido {label}. Escanea el siguiente o cierra."));
                });
            }
            Ok(Some(Scanned::Pit(pit))) => {
                let label = format!("pit {} · {}", pit.team_number.map(|n| n.to_string()).unwrap_or_default(), pit.team_name);
                spawn_local(async move {
                    message.set(import(s, vec![], vec![pit]).await);
                    status.set(format!("Recibido {label}. Escanea el siguiente o cierra."));
                });
            }
            Ok(None) => {
                if let Some((have, total)) = asm.with_value(|a| a.progress(&id)) {
                    status.set(format!("Parte {have} de {total} leída; muestra la siguiente"));
                }
            }
            Err(e) => status.set(e.0),
        }
    };

    Effect::new(move |_| {
        let Some(video) = video_ref.get() else { return };
        let video: HtmlVideoElement = video;
        stop_camera();
        let my_gen = SCAN_GEN.with(Cell::get);
        spawn_local(async move {
            let Ok(media) = window().navigator().media_devices() else {
                status.set("No hay permiso de cámara. Usa el archivo .json.".into());
                return;
            };
            let constraints = MediaStreamConstraints::new();
            let v = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&v, &"facingMode".into(), &"environment".into());
            constraints.set_video(&v);
            let stream = match media.get_user_media_with_constraints(&constraints) {
                Ok(p) => JsFuture::from(p).await,
                Err(e) => Err(e),
            };
            let Ok(stream) = stream.map(|s| s.unchecked_into::<MediaStream>()) else {
                status.set("No hay permiso de cámara. Usa el archivo .json.".into());
                return;
            };
            if SCAN_GEN.with(Cell::get) != my_gen {
                for t in stream.get_tracks().iter() {
                    if let Ok(track) = t.dyn_into::<web_sys::MediaStreamTrack>() { track.stop(); }
                }
                return;
            }
            video.set_src_object(Some(&stream));
            let _ = video.play();
            STREAM.with(|s| *s.borrow_mut() = Some(stream));
            let canvas: HtmlCanvasElement = document().create_element("canvas").unwrap().unchecked_into();
            while SCAN_GEN.with(Cell::get) == my_gen {
                if let Some(text) = read_frame(&video, &canvas) {
                    on_text(text);
                }
                sleep_ms(120).await;
            }
        });
    });
    on_cleanup(stop_camera);

    view! {
        <div class="modal" role="dialog" data-testid="scanner">
            <div class="modal-body">
                <video node_ref=video_ref playsinline=true muted=true class="scanner-video"></video>
                <p>{move || status.get()}</p>
                <button type="button" class="primary" on:click=move |_| { stop_camera(); on_close.run(()) }>"Cerrar"</button>
            </div>
        </div>
    }
}
