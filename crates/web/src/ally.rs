//! Ally card: what we show our alliance partner in the queue before the match.
//! Our AUTO route on the field, and in big type what we ask: TIP before X s, else go
//! park on a side of the LOADING ZONE and free your shooting side. X, the side and the
//! CELL are saved with the match as a board op, so every device sees the same card.

use leptos::prelude::*;
use scouting_core::board::{AllyPlan, Pt};
use serde::Deserialize;
use std::sync::OnceLock;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::browser;
use crate::field::{draw_field, flower, heading, pedro, robot_at_pose, BLUE, RED};
use crate::icons::icon;

const DATA: &str = include_str!("../assets/tarjeta-aliado.json");

#[derive(Deserialize)]
pub struct CardData {
    park: Park,
    robot_in: RobotSize,
    ally_deadline_s: Sourced,
    ally_shoot_after_s: Sourced,
    pub routes: Vec<Route>,
}

#[derive(Deserialize)]
struct Park {
    abajo: [f32; 3],
    arriba: [f32; 3],
}

#[derive(Deserialize)]
struct RobotSize {
    length: f32,
}

#[derive(Deserialize)]
struct Sourced {
    value: f32,
    fuente: String,
}

#[derive(Deserialize, Clone, PartialEq)]
pub struct Route {
    pub id: String,
    pub name: String,
    us: Vec<Step>,
    #[serde(default)]
    ally: Vec<Step>,
}

#[derive(Deserialize, Clone, PartialEq)]
struct Step {
    pose: Pose,
    label: String,
    #[serde(default)]
    shot: Option<String>,
}

#[derive(Deserialize, Clone, PartialEq)]
#[serde(untagged)]
enum Pose {
    At([f32; 3]),
    Named(String),
}

pub fn data() -> &'static CardData {
    static D: OnceLock<CardData> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(DATA).expect("tarjeta-aliado.json"))
}

fn other(side: &str) -> &'static str {
    if side == "abajo" { "arriba" } else { "abajo" }
}

/// The card a match starts with: qualis route for Q matches, else the playoffs one.
pub fn default_plan(match_label: &str) -> AllyPlan {
    let d = data();
    let route = if match_label.starts_with('Q') { "qualis-lado" } else { "playoffs" };
    let ally_park = d
        .routes
        .iter()
        .find(|r| r.id == route)
        .and_then(|r| r.ally.last())
        .map(|s| if s.label.to_lowercase().contains("abajo") { "abajo" } else { "arriba" })
        .unwrap_or("arriba");
    AllyPlan { route: route.into(), deadline_s: d.ally_deadline_s.value, park: ally_park.into(), cell: "fondo".into() }
}

fn pose_of(step: &Step, park_side: &str) -> [f32; 3] {
    match &step.pose {
        Pose::At(p) => *p,
        Pose::Named(_) => if park_side == "abajo" { data().park.abajo } else { data().park.arriba },
    }
}

fn draw_card(canvas: &HtmlCanvasElement, route: &Route, plan: &AllyPlan, blue: bool) {
    let Some(ctx) = canvas.get_context("2d").ok().flatten().map(|c| c.unchecked_into::<CanvasRenderingContext2d>()) else { return };
    let w = f64::from(canvas.width());
    let px = |v: f32| f64::from(v) * w;
    draw_field(&ctx, w, true, true);
    let us_c = if blue { BLUE } else { RED };
    let robot = data().robot_in.length;
    let path = |steps: &[Step], park: &str, color: &str, dashed: bool| {
        let pts: Vec<(Pt, [f32; 3])> = steps.iter().map(|s| { let p = pose_of(s, park); (pedro(p[0], p[1], blue), p) }).collect();
        ctx.set_stroke_style_str(color);
        ctx.set_line_width(w / if dashed { 220.0 } else { 150.0 });
        ctx.set_line_cap("round");
        ctx.set_line_join("round");
        let dash = js_sys::Array::of2(&(w / 70.0).into(), &(w / 110.0).into());
        let solid = js_sys::Array::new();
        let _ = ctx.set_line_dash(if dashed { &dash } else { &solid });
        ctx.begin_path();
        for (i, (p, _)) in pts.iter().enumerate() {
            if i == 0 { ctx.move_to(px(p[0]), px(p[1])) } else { ctx.line_to(px(p[0]), px(p[1])) }
        }
        ctx.stroke();
        let _ = ctx.set_line_dash(&js_sys::Array::new());
        pts
    };
    // The ally's route first (under ours), then ours.
    let ally_pts = path(&route.ally, &plan.park, "rgba(249,254,252,0.55)", true);
    let us_pts = path(&route.us, other(&plan.park), us_c, false);
    // Shots: a small flower-like burst toward the CELL; numbered stops for us.
    let mut n = 0;
    let mut last: Option<Pt> = None;
    for (step, (p, raw)) in route.us.iter().zip(&us_pts) {
        if last == Some(*p) && step.shot.is_some() {
            // Same pose as the previous stop: a shot from there.
            flower(&ctx, px(p[0]) + w / 40.0, px(p[1]) - w / 40.0, w / 90.0);
            continue;
        }
        last = Some(*p);
        n += 1;
        robot_at_pose(&ctx, w, *p, heading(raw[2], blue), us_c, if blue { "#0e1b33" } else { "#2a1012" }, &n.to_string(), robot);
        if step.shot.is_some() {
            flower(&ctx, px(p[0]) + w / 40.0, px(p[1]) - w / 40.0, w / 90.0);
        }
    }
    if let Some((p, raw)) = ally_pts.last() {
        robot_at_pose(&ctx, w, *p, heading(raw[2], blue), "#F9FEFC", "#26252b", "A", robot);
    }
    if route.ally.is_empty() {
        // No ally route in the file: show where we ask them to park.
        let pk = if plan.park == "abajo" { data().park.abajo } else { data().park.arriba };
        robot_at_pose(&ctx, w, pedro(pk[0], pk[1], blue), heading(pk[2], blue), "#F9FEFC", "#26252b", "A", robot);
    }
}

#[component]
pub fn AllyCard(
    match_label: Signal<String>,
    /// Our alliance partner(s): number and name.
    partners: Signal<Vec<(u32, String)>>,
    #[prop(into)] plan: Signal<AllyPlan>,
    /// Our alliance is blue.
    #[prop(into)]
    blue: Signal<bool>,
    on_change: Callback<AllyPlan>,
    on_close: Callback<()>,
) -> impl IntoView {
    let d = data();
    let route = Memo::new(move |_| {
        let id = plan.with(|p| p.route.clone());
        d.routes.iter().find(|r| r.id == id).cloned().unwrap_or_else(|| d.routes[0].clone())
    });
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let redraw = move || {
        let Some(c) = canvas_ref.get_untracked() else { return };
        let css = c.client_width().max(1);
        let dpr = browser::window().device_pixel_ratio().clamp(1.0, 3.0);
        let size = (f64::from(css) * dpr).round() as u32;
        if c.width() != size {
            c.set_width(size);
            c.set_height(size);
        }
        draw_card(&c, &route.get_untracked(), &plan.get_untracked(), blue.get_untracked());
    };
    Effect::new(move |_| {
        route.track();
        plan.track();
        blue.track();
        canvas_ref.track();
        let cb = wasm_bindgen::closure::Closure::once_into_js(redraw);
        let _ = browser::window().request_animation_frame(cb.unchecked_ref());
    });
    let _rs = window_event_listener(leptos::ev::resize, move |_| redraw());

    let set = move |f: &dyn Fn(&mut AllyPlan)| {
        let mut p = plan.get_untracked();
        f(&mut p);
        on_change.run(p);
    };
    let seg = move |id: &'static str, text: &'static str, on: Signal<bool>, act: Callback<()>| view! {
        <button type="button" data-testid=id class=move || if on.get() { "seg on" } else { "seg" } aria-pressed=move || on.get().to_string()
            on:click=move |_| act.run(())>{text}</button>
    };
    let cell_name = move || if plan.with(|p| p.cell == "publico") { "CELL del público" } else { "CELL del fondo" };

    view! {
        <div class="ally-sheet" data-testid="ally-card" role="dialog" aria-label="Tarjeta del aliado">
            <div class=move || if blue.get() { "ally-card is-blue" } else { "ally-card is-red" }>
                <header class="ally-head">
                    <div>
                        <p class="label-caps">"Tarjeta del aliado"</p>
                        <h2>{move || match_label.get()} <span class="ally-side">{move || if blue.get() { "Alianza azul" } else { "Alianza roja" }}</span></h2>
                        <p class="ally-for" data-testid="ally-for">{move || {
                            let p = partners.get();
                            if p.is_empty() { String::new() } else {
                                format!("Para {}", p.iter().map(|(n, name)| if name.is_empty() { n.to_string() } else { format!("{n} · {name}") }).collect::<Vec<_>>().join(", "))
                            }
                        }}</p>
                    </div>
                    <button type="button" class="ghost icon-btn" data-testid="ally-card-close" aria-label="Cerrar" on:click=move |_| on_close.run(())>{icon("close")}</button>
                </header>

                <section class="ally-ask" data-testid="ally-ask">
                    <p class="ask-main">
                        "Haz tu TIP antes de los " <b class="ask-x" data-testid="ally-deadline">{move || fmt_s(plan.with(|p| p.deadline_s))}</b>
                        "; si no, vete a estacionar y libera tu lado de tiro."
                    </p>
                    <div class="ask-facts">
                        <div class="fact"><span class="label-caps">"Estaciónate"</span><b data-testid="ally-park-text">{move || if plan.with(|p| p.park == "abajo") { "ABAJO de la LOADING ZONE" } else { "ARRIBA de la LOADING ZONE" }}</b></div>
                        <div class="fact"><span class="label-caps">"Tira a la"</span><b data-testid="ally-cell-text">{cell_name}</b></div>
                        <div class="fact"><span class="label-caps">"Puedes tirar desde"</span><b>{fmt_s(d.ally_shoot_after_s.value)}</b></div>
                    </div>
                </section>

                <div class="ally-body">
                    <div class="ally-field">
                        <canvas node_ref=canvas_ref class="ally-canvas" data-testid="ally-canvas"></canvas>
                        <p class="legend small"><i class="sw sw-us"></i>"Nosotros" <i class="sw sw-ally"></i>"Aliado (A)" <i class="sw sw-shot"></i>"Tiro"</p>
                    </div>
                    <div class="ally-controls">
                        <p class="label-caps">"Nuestra ruta de AUTO"</p>
                        <div class="seg-row wrap">
                            {d.routes.iter().map(|r| {
                                let id = r.id.clone();
                                let id2 = id.clone();
                                view! {
                                    <button type="button" data-testid=format!("ally-route-{}", r.id)
                                        class=move || if plan.with(|p| p.route == id) { "seg on" } else { "seg" }
                                        on:click=move |_| { let id = id2.clone(); set(&move |p| p.route = id.clone()) }>{r.name.clone()}</button>
                                }
                            }).collect_view()}
                        </div>
                        <p class="label-caps">"TIP antes de (s)"</p>
                        <div class="stepper ally-stepper">
                            <button type="button" class="step minus" data-testid="ally-deadline-minus" aria-label="Menos segundos"
                                on:click=move |_| set(&|p| p.deadline_s = (p.deadline_s - 0.5).max(0.0))>"−"</button>
                            <span class="step-value">{move || fmt_s(plan.with(|p| p.deadline_s))}</span>
                            <button type="button" class="step plus" data-testid="ally-deadline-plus" aria-label="Más segundos"
                                on:click=move |_| set(&|p| p.deadline_s = (p.deadline_s + 0.5).min(30.0))>"+"</button>
                        </div>
                        <p class="label-caps">"Se estaciona"</p>
                        <div class="seg-row">
                            {seg("ally-park-arriba", "Arriba de la LZ", Signal::derive(move || plan.with(|p| p.park != "abajo")), Callback::new(move |_| set(&|p| p.park = "arriba".into())))}
                            {seg("ally-park-abajo", "Abajo de la LZ", Signal::derive(move || plan.with(|p| p.park == "abajo")), Callback::new(move |_| set(&|p| p.park = "abajo".into())))}
                        </div>
                        <p class="label-caps">"Tira a la CELL"</p>
                        <div class="seg-row">
                            {seg("ally-cell-fondo", "Del fondo", Signal::derive(move || plan.with(|p| p.cell != "publico")), Callback::new(move |_| set(&|p| p.cell = "fondo".into())))}
                            {seg("ally-cell-publico", "Del público", Signal::derive(move || plan.with(|p| p.cell == "publico")), Callback::new(move |_| set(&|p| p.cell = "publico".into())))}
                        </div>
                        <ol class="route-steps">
                            {move || {
                                let r = route.get();
                                let mut n = 0;
                                let mut last: Option<[f32; 3]> = None;
                                r.us.iter().filter_map(|s| {
                                    let p = pose_of(s, other(&plan.with(|p| p.park.clone())));
                                    let same = last == Some(p);
                                    last = Some(p);
                                    if !same { n += 1; }
                                    let shot = s.shot.is_some();
                                    Some(view! { <li class=if shot { "is-shot" } else { "" }><span class="n">{if same { "↳".to_string() } else { n.to_string() }}</span>{s.label.clone()}</li> })
                                }).collect_view()
                            }}
                        </ol>
                        <p class="help">
                            {format!("Límite del TIP por omisión: {} ({}). Desde cuándo puede tirar: {}", fmt_s(d.ally_deadline_s.value), d.ally_deadline_s.fuente, d.ally_shoot_after_s.fuente)}
                        </p>
                    </div>
                </div>
            </div>
        </div>
    }
}

fn fmt_s(v: f32) -> String {
    if v.fract() == 0.0 { format!("{} s", v as i64) } else { format!("{v:.1} s") }
}
