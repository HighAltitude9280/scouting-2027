//! Strategy board: field canvas drawn from Rust, one board per match, shared.

use leptos::prelude::*;
use leptos::task::spawn_local;
use scouting_core::analysis::team_summaries;
use scouting_core::board::{board_key, fold, redo_target, simplify, stamp_after, tile_center, undo_target, Action, Board, Op, Phase, PhaseBoard, Pt, Side};
use scouting_core::sync::{Change, Kind};
use std::cell::RefCell;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, PointerEvent};

use crate::browser::{self, iso_now, now_ms, uuid};
use crate::field::{cell_at, draw_field, round_rect, side_color};
use crate::ally::{default_plan, AllyCard};
use crate::icons::icon;
use crate::state::state;
use crate::sync;

/// Robot token half-size, in field units (a robot is ~18 in on a 144 in field).
const ROBOT: f32 = 0.0625;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Trace,
    Move,
    Draw,
}

/// In-progress gesture; lives outside the reactive graph so a drag costs no
/// signal updates until it ends.
#[derive(Default)]
struct Gesture {
    kind: Option<GestureKind>,
    points: Vec<Pt>,
    start: Pt,
    moved: bool,
}

#[derive(Clone, Copy)]
enum GestureKind {
    Trace(u32),
    Move(u32),
    Draw(Side),
    Tap,
}

thread_local! {
    static GESTURE: RefCell<Gesture> = RefCell::new(Gesture::default());
    /// How long each of the last frames took to draw (ms), for the fps check.
    static FRAMES: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    /// What the last frame showed, for the browser tests.
    static LAST: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Gesture being drawn: stroke colour, its points, and a robot being dragged.
type Live<'a> = (Option<Side>, &'a [Pt], Option<(u32, Pt)>);

struct Scene<'a> {
    phase: &'a PhaseBoard,
    red: &'a [u32],
    starts: &'a [(u32, Pt)],
    selected: Option<u32>,
    live: Option<Live<'a>>,
}

fn team_side(red: &[u32], team: u32) -> Side {
    if red.contains(&team) { Side::Red } else { Side::Blue }
}

fn draw(canvas: &HtmlCanvasElement, sc: &Scene) {
    let Some(ctx) = canvas.get_context("2d").ok().flatten().map(|c| c.unchecked_into::<CanvasRenderingContext2d>()) else { return };
    let perf = browser::window().performance();
    let t0 = perf.as_ref().map(|p| p.now()).unwrap_or(0.0);
    let w = f64::from(canvas.width());
    let px = |v: f32| f64::from(v) * w;
    draw_field(&ctx, w, sc.phase.red_up, sc.phase.blue_up);
    // Start tiles from our scouting (dashed outline).
    let dash = js_sys::Array::of2(&JsValue::from(w / 120.0), &JsValue::from(w / 160.0));
    ctx.set_line_width(w / 300.0);
    let _ = ctx.set_line_dash(&dash);
    for (team, p) in sc.starts {
        ctx.set_stroke_style_str(side_color(team_side(sc.red, *team)));
        ctx.stroke_rect(px(p[0] - 1.0 / 12.0) + 3.0, px(p[1] - 1.0 / 12.0) + 3.0, px(1.0 / 6.0) - 6.0, px(1.0 / 6.0) - 6.0);
    }
    // Free strokes: dashed.
    ctx.set_line_width(w / 220.0);
    ctx.set_line_cap("round");
    ctx.set_line_join("round");
    let line = |ctx: &CanvasRenderingContext2d, pts: &[Pt]| {
        ctx.begin_path();
        for (i, p) in pts.iter().enumerate() {
            if i == 0 { ctx.move_to(px(p[0]), px(p[1])) } else { ctx.line_to(px(p[0]), px(p[1])) }
        }
        ctx.stroke();
    };
    for (side, pts) in &sc.phase.strokes {
        ctx.set_stroke_style_str(side_color(*side));
        line(&ctx, pts);
    }
    let _ = ctx.set_line_dash(&js_sys::Array::new());
    ctx.set_line_width(w / 170.0);
    for p in &sc.phase.paths {
        ctx.set_stroke_style_str(side_color(team_side(sc.red, p.team)));
        line(&ctx, &p.points);
    }
    // Gesture in progress.
    let mut robots: Vec<(u32, Pt)> = sc.phase.robots.iter().map(|(t, p)| (*t, *p)).collect();
    if let Some((side, pts, moving)) = sc.live {
        if let Some(side) = side {
            if moving.is_none() {
                let _ = ctx.set_line_dash(&dash);
            }
            ctx.set_stroke_style_str(side_color(side));
            line(&ctx, pts);
            let _ = ctx.set_line_dash(&js_sys::Array::new());
        }
        if let Some((team, at)) = moving {
            robots.retain(|(t, _)| *t != team);
            robots.push((team, at));
        }
    }
    // Robots.
    ctx.set_font(&format!("800 {}px -apple-system, sans-serif", (w / 40.0).round()));
    for (team, p) in robots {
        let c = side_color(team_side(sc.red, team));
        let (x, y, s) = (px(p[0] - ROBOT), px(p[1] - ROBOT), px(ROBOT * 2.0));
        round_rect(&ctx, x, y, s, s, s / 6.0);
        ctx.set_fill_style_str(if team_side(sc.red, team) == Side::Red { "#2a1012" } else { "#0e1b33" });
        ctx.fill();
        ctx.set_line_width(if sc.selected == Some(team) { w / 110.0 } else { w / 180.0 });
        ctx.set_stroke_style_str(if sc.selected == Some(team) { "#F9FEFC" } else { c });
        ctx.stroke();
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        ctx.set_fill_style_str("#F9FEFC");
        let _ = ctx.fill_text(&team.to_string(), px(p[0]), px(p[1]));
    }
    let summary = serde_json::json!({
        "robots": sc.phase.robots.iter().map(|(t, p)| (t.to_string(), [p[0], p[1]])).collect::<std::collections::BTreeMap<_, _>>(),
        "paths": sc.phase.paths.len(),
        "strokes": sc.phase.strokes.len(),
        "redUp": sc.phase.red_up,
        "blueUp": sc.phase.blue_up,
    });
    LAST.with(|l| *l.borrow_mut() = summary.to_string());
    let t1 = perf.as_ref().map(|p| p.now()).unwrap_or(0.0);
    FRAMES.with(|f| {
        let mut f = f.borrow_mut();
        f.push(t1 - t0);
        if f.len() > 600 {
            f.drain(..300);
        }
    });
}

fn field_point(canvas: &HtmlCanvasElement, ev: &PointerEvent) -> Pt {
    let r = canvas.get_bounding_client_rect();
    let x = ((f64::from(ev.client_x()) - r.left()) / r.width()).clamp(0.0, 1.0);
    let y = ((f64::from(ev.client_y()) - r.top()) / r.height()).clamp(0.0, 1.0);
    [x as f32, y as f32]
}

fn robot_at(phase: &PhaseBoard, p: Pt) -> Option<u32> {
    phase
        .robots
        .iter()
        .filter(|(_, r)| (r[0] - p[0]).abs() <= ROBOT * 1.2 && (r[1] - p[1]).abs() <= ROBOT * 1.2)
        .min_by(|a, b| {
            let d = |r: &Pt| (r[0] - p[0]).powi(2) + (r[1] - p[1]).powi(2);
            d(a.1).total_cmp(&d(b.1))
        })
        .map(|(t, _)| *t)
}

/// One decimal, or a muted word when there is no data (no dashes in v3).
fn fmt1(v: Option<f64>, missing: &'static str) -> AnyView {
    match v {
        Some(v) => format!("{v:.1}").into_any(),
        None => view! { <span class="none">{missing}</span> }.into_any(),
    }
}

#[component]
pub fn BoardView() -> impl IntoView {
    let s = state();
    let device = RwSignal::new(String::new());
    spawn_local(async move { device.set(sync::device_id().await) });

    // Which match: our next one if the schedule has it, else what the user types.
    // With our matches in the schedule the picker is a dropdown of only those; "Otro partido…"
    // (or no schedule yet) switches to typing any label, e.g. a playoff FTCScout has not posted.
    let schedule = Memo::new(move |_| s.event.with(|e| e.as_ref().map(|e| e.matches.clone()).unwrap_or_default()));
    let ours_list = Memo::new(move |_| {
        let us = s.settings.with(|x| x.team_number);
        schedule.with(|m| m.iter().filter(|m| m.red.contains(&us) || m.blue.contains(&us)).cloned().collect::<Vec<_>>())
    });
    let typing = RwSignal::new(false);
    let label = RwSignal::new(String::new());
    // Until someone picks a match, the board follows the schedule: opened before FTCScout
    // answered it showed Q1, and must move to our next match when the schedule arrives.
    let auto = RwSignal::new(true);
    let pick = move |l: String| {
        auto.set(false);
        label.set(l);
    };
    Effect::new(move |_| {
        if let Some(l) = s.open_board.get() {
            typing.set(false);
            pick(l);
            s.open_board.set(None);
            return;
        }
        if !auto.get_untracked() {
            return;
        }
        let team = s.settings.with(|x| x.team_number);
        let first = schedule.with(|m| m.iter().find(|m| !m.played && (m.red.contains(&team) || m.blue.contains(&team))).or(m.first()).map(|m| m.label.clone()));
        label.set(first.unwrap_or_else(|| "Q1".into()));
    });
    let key = Memo::new(move |_| board_key(&s.settings.with(|x| x.event_code.clone()), &label.get()));

    let ops: RwSignal<Vec<Op>> = RwSignal::new(vec![]);
    Effect::new(move |_| {
        let k = key.get();
        s.remote_rev.track();
        spawn_local(async move {
            let mine: Vec<Op> = sync::shared(Kind::BoardOp).await.into_iter().filter_map(|c| serde_json::from_value::<Op>(c.data).ok()).filter(|o| o.board == k).collect();
            if key.get_untracked() == k {
                ops.set(mine);
            }
        });
    });
    let board: Memo<Board> = Memo::new(move |_| ops.with(|o| fold(o)));

    let phase = RwSignal::new(Phase::Auto);
    let mode = RwSignal::new(Mode::Trace);
    let selected: RwSignal<Option<u32>> = RwSignal::new(None);
    let full = RwSignal::new(false);
    let saved = RwSignal::new("Sin cambios".to_string());

    // Teams: from the schedule, else from a Teams op on the board.
    let teams = Memo::new(move |_| {
        let l = label.get();
        let from_schedule = schedule.with(|m| m.iter().find(|m| m.label.eq_ignore_ascii_case(&l)).map(|m| (m.red.clone(), m.blue.clone())));
        from_schedule.or_else(|| board.with(|b| b.teams.clone())).unwrap_or_default()
    });
    let red = Memo::new(move |_| teams.with(|t| t.0.clone()));
    let us = move || s.settings.with(|x| x.team_number);
    let ours = Memo::new(move |_| teams.with(|(r, b)| r.contains(&us()) || b.contains(&us())));
    let we_blue = Memo::new(move |_| teams.with(|(_, b)| b.contains(&us())));
    let ally_open = RwSignal::new(false);
    // Our partner(s) in this match, with names, for the ally card header.
    let partners = Signal::derive(move || {
        let (r, b) = teams.get();
        let mine = if b.contains(&us()) { b } else { r };
        mine.into_iter().filter(|t| *t != us()).map(|t| {
            let name = s.event.with(|e| e.as_ref().and_then(|e| e.teams.iter().find(|x| x.team_number == t).map(|x| x.name.clone()))).unwrap_or_default();
            (t, name)
        }).collect::<Vec<_>>()
    });
    let ally_plan = Signal::derive(move || board.with(|b| b.ally.clone()).unwrap_or_else(|| default_plan(&label.get())));
    let summaries = Memo::new(move |_| {
        let code = s.settings.with(|x| x.event_code.clone());
        let recs: Vec<_> = s.records.with(|r| r.iter().filter(|r| r.event_code == code).cloned().collect());
        s.event.with(|e| e.as_ref().map(|e| team_summaries(&recs, e)).unwrap_or_default())
    });
    // Most frequent AUTO start tile per team, from our scouting.
    let starts = Memo::new(move |_| {
        let code = s.settings.with(|x| x.event_code.clone());
        let (r, b) = teams.get();
        r.into_iter()
            .chain(b)
            .filter_map(|t| {
                let mut counts: std::collections::BTreeMap<String, u32> = Default::default();
                s.records.with(|recs| {
                    for rec in recs.iter().filter(|x| x.event_code == code && x.team_number == Some(t)) {
                        if let Some(tile) = &rec.auto_start_tile {
                            *counts.entry(tile.clone()).or_default() += 1;
                        }
                    }
                });
                let tile = counts.into_iter().max_by_key(|(_, n)| *n)?.0;
                Some((t, tile_center(&tile)?))
            })
            .collect::<Vec<_>>()
    });

    let push = move |p: Phase, action: Action| {
        let at = ops.with_untracked(|o| stamp_after(now_ms(), o));
        let op = Op { id: uuid(), board: key.get_untracked(), phase: p, at, device: device.get_untracked(), action };
        ops.update(|o| o.push(op.clone()));
        saved.set("Guardando…".into());
        spawn_local(async move {
            let change = Change { kind: Kind::BoardOp, key: op.id.clone(), updated_at: iso_now(), data: serde_json::to_value(&op).unwrap_or_default() };
            sync::put_shared(s, change).await;
            saved.set("Guardado en este dispositivo".into());
        });
    };

    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let redraw = move || {
        let Some(c) = canvas_ref.get_untracked() else { return };
        let b = board.get_untracked();
        let ph = b.phase(phase.get_untracked());
        let red_teams = red.get_untracked();
        let st = starts.get_untracked();
        let shown: Vec<(u32, Pt)> = if phase.get_untracked() == Phase::Auto { st } else { vec![] };
        GESTURE.with(|g| {
            let g = g.borrow();
            let live = match g.kind {
                Some(GestureKind::Trace(t)) => Some((Some(team_side(&red_teams, t)), g.points.as_slice(), g.points.last().map(|p| (t, *p)))),
                Some(GestureKind::Move(t)) => Some((None, g.points.as_slice(), g.points.last().map(|p| (t, *p)))),
                Some(GestureKind::Draw(side)) => Some((Some(side), g.points.as_slice(), None)),
                _ => None,
            };
            draw(&c, &Scene { phase: &ph, red: &red_teams, starts: &shown, selected: selected.get_untracked(), live });
        });
    };
    // Size the canvas to its box (and the device pixel ratio), then draw.
    let resize = move || {
        let Some(c) = canvas_ref.get_untracked() else { return };
        let css = c.client_width().max(1);
        let dpr = browser::window().device_pixel_ratio().clamp(1.0, 3.0);
        let px = (f64::from(css) * dpr).round() as u32;
        if c.width() != px {
            c.set_width(px);
            c.set_height(px);
        }
        redraw();
    };
    Effect::new(move |_| {
        board.track();
        phase.track();
        selected.track();
        starts.track();
        full.track();
        canvas_ref.track();
        request_frame(resize);
    });
    let _rs = window_event_listener(leptos::ev::resize, move |_| resize());

    let on_down = move |ev: PointerEvent| {
        let Some(c) = canvas_ref.get_untracked() else { return };
        let _ = c.set_pointer_capture(ev.pointer_id());
        let p = field_point(&c, &ev);
        let ph = board.get_untracked().phase(phase.get_untracked());
        let hit = robot_at(&ph, p);
        let kind = match (mode.get_untracked(), hit, selected.get_untracked()) {
            (Mode::Trace, Some(t), _) => GestureKind::Trace(t),
            (Mode::Move, Some(t), _) => GestureKind::Move(t),
            (Mode::Draw, _, sel) => GestureKind::Draw(sel.map(|t| team_side(&red.get_untracked(), t)).unwrap_or_else(|| {
                let us = s.settings.with_untracked(|x| x.team_number);
                if red.get_untracked().contains(&us) { Side::Red } else { Side::Blue }
            })),
            _ => GestureKind::Tap,
        };
        if let Some(t) = hit {
            selected.set(Some(t));
        }
        GESTURE.with(|g| *g.borrow_mut() = Gesture { kind: Some(kind), points: vec![p], start: p, moved: false });
        crate::perf::gesture_start();
        redraw();
    };
    let on_move = move |ev: PointerEvent| {
        let Some(c) = canvas_ref.get_untracked() else { return };
        let active = GESTURE.with(|g| g.borrow().kind.is_some());
        if !active {
            return;
        }
        // Coalesced events give every sample the pen produced since the last frame.
        let samples: Vec<PointerEvent> = ev.get_coalesced_events().iter().filter_map(|e| e.dyn_into().ok()).collect();
        GESTURE.with(|g| {
            let mut g = g.borrow_mut();
            for e in if samples.is_empty() { vec![ev.clone()] } else { samples } {
                let p = field_point(&c, &e);
                if ((p[0] - g.start[0]).powi(2) + (p[1] - g.start[1]).powi(2)).sqrt() > 0.01 {
                    g.moved = true;
                }
                g.points.push(p);
            }
        });
        redraw();
    };
    let on_up = move |_ev: PointerEvent| {
        crate::perf::gesture_end();
        let g = GESTURE.with(|g| std::mem::take(&mut *g.borrow_mut()));
        let Some(kind) = g.kind else { return };
        let p = phase.get_untracked();
        let last = *g.points.last().unwrap_or(&g.start);
        match kind {
            GestureKind::Trace(t) if g.moved => push(p, Action::Trace { team: t, points: simplify(&g.points, 0.004) }),
            GestureKind::Move(t) if g.moved => push(p, Action::Place { team: t, at: last }),
            GestureKind::Draw(side) if g.moved => push(p, Action::Stroke { side, points: simplify(&g.points, 0.004) }),
            _ if !g.moved => {
                let ph = board.get_untracked().phase(p);
                if let Some((side, up)) = cell_at(last) {
                    push(p, Action::Cell { side, up });
                } else if let Some(t) = selected.get_untracked().filter(|t| !ph.robots.contains_key(t)) {
                    push(p, Action::Place { team: t, at: last });
                }
            }
            _ => {}
        }
        redraw();
    };

    let can_undo = Memo::new(move |_| ops.with(|o| undo_target(o, phase.get(), &device.get()).is_some()));
    let can_redo = Memo::new(move |_| ops.with(|o| redo_target(o, phase.get(), &device.get()).is_some()));
    let has_drawings = Memo::new(move |_| board.with(|b| { let ph = b.phase(phase.get()); !ph.paths.is_empty() || !ph.strokes.is_empty() }));
    let on_field = move |t: u32| board.with(|b| b.phase(phase.get()).robots.contains_key(&t));

    let total = move |side: Side| {
        let (r, b) = teams.get();
        let list = if side == Side::Red { r } else { b };
        let sum: f64 = summaries.with(|sm| list.iter().filter_map(|t| sm.iter().find(|x| x.team_number == *t)?.season_opr.as_ref().map(|o| o.tot)).sum());
        format!("{sum:.1}")
    };
    let tips = move |t: u32| {
        let code = s.settings.with(|x| x.event_code.clone());
        s.records.with(|recs| {
            let v: Vec<f64> = recs.iter().filter(|r| r.event_code == code && r.team_number == Some(t)).map(|r| f64::from(r.auto_tips_closed + r.teleop_tips_closed)).collect();
            (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
        })
    };

    let tool = move |id: &'static str, text: &'static str, m: Mode| view! {
        <button type="button" data-testid=id class=move || if mode.get() == m { "on" } else { "" } on:click=move |_| mode.set(m)>{text}</button>
    };

    const OTHER: &str = "__other";
    let match_picked = move |ev: web_sys::Event| {
        let v = event_target_value(&ev);
        if v == OTHER {
            typing.set(true);
        } else {
            pick(v);
        }
    };
    let match_options = move || {
        let us = s.settings.with(|x| x.team_number);
        let cur = label.get();
        let list = ours_list.get();
        let join = |v: &[u32]| v.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
        let mut opts: Vec<AnyView> = Vec::new();
        if !list.iter().any(|m| m.label == cur) {
            opts.push(view! { <option value=cur.clone() selected=true>{cur.clone()}</option> }.into_any());
        }
        for m in list {
            let red = m.red.contains(&us);
            let (own, rival) = if red { (&m.red, &m.blue) } else { (&m.blue, &m.red) };
            let ally: Vec<u32> = own.iter().copied().filter(|t| *t != us).collect();
            let time = m.scheduled_start_time.as_deref().map(|t| format!(" · {}", crate::analysis::local_time(t))).unwrap_or_default();
            let done = if m.played { " · jugado" } else { "" };
            let text = format!("{}{time} · {} · con {} vs {}{done}", m.label, if red { "rojo" } else { "azul" }, join(&ally), join(rival));
            let sel = m.label == cur;
            opts.push(view! { <option value=m.label.clone() selected=sel>{text}</option> }.into_any());
        }
        opts.push(view! { <option value=OTHER>"Otro partido…"</option> }.into_any());
        opts.collect_view()
    };

    view! {
        <section class=move || if full.get() { "view board-view full" } else { "view board-view" }>
            <div class="board-head">
                <label class="field inline">
                    <span class="field-label">"Partido"</span>
                    {move || if typing.get() || ours_list.with(Vec::is_empty) {
                        view! {
                            <input data-testid="board-match" list="board-matches"
                                placeholder=move || if typing.get() { label.get() } else { "Q12".into() }
                                prop:value=move || if typing.get() { String::new() } else { label.get() }
                                on:change=move |ev| {
                                    let v = event_target_value(&ev).trim().to_uppercase();
                                    if !v.is_empty() { pick(v) }
                                } />
                        }.into_any()
                    } else {
                        view! { <select data-testid="board-match" on:change=match_picked>{match_options}</select> }.into_any()
                    }}
                    <datalist id="board-matches">
                        {move || schedule.get().into_iter().map(|m| view! { <option value=m.label.clone()></option> }).collect_view()}
                    </datalist>
                </label>
                {move || (typing.get() && !ours_list.with(Vec::is_empty)).then(|| view! {
                    <button type="button" data-testid="board-match-ours" on:click=move |_| typing.set(false)>"Nuestros partidos"</button>
                })}
                <span class="muted small" data-testid="board-saved">{move || saved.get()}</span>
                {move || ours.get().then(|| view! {
                    <button type="button" class="primary ally-open" data-testid="ally-card-open" on:click=move |_| ally_open.set(true)>
                        {icon("card")}"Tarjeta del aliado"
                    </button>
                })}
            </div>
            {move || ally_open.get().then(|| view! {
                <AllyCard match_label=Signal::derive(move || label.get()) partners=partners plan=ally_plan blue=Signal::derive(move || we_blue.get())
                    on_change=Callback::new(move |p| push(Phase::Auto, Action::Ally { plan: p }))
                    on_close=Callback::new(move |_| ally_open.set(false)) />
            })}
            <div class="board-layout">
                <div class="board-canvas-wrap">
                    <canvas node_ref=canvas_ref class="board-canvas" data-testid="board-canvas"
                        on:pointerdown=on_down on:pointermove=on_move on:pointerup=on_up on:pointercancel=on_up></canvas>
                </div>
                <aside class="board-panel">
                    <div class="phase-tabs">
                        {Phase::ALL.map(|p| view! {
                            <button type="button" data-testid=format!("board-phase-{}", p.id()) class=move || if phase.get() == p { "on" } else { "" } on:click=move |_| phase.set(p)>{p.label()}</button>
                        }).into_iter().collect_view()}
                    </div>
                    <div class="tool-grid">
                        {tool("mode-trace", "Trazar", Mode::Trace)}
                        {tool("mode-move", "Reubicar", Mode::Move)}
                        {tool("mode-draw", "Dibujar", Mode::Draw)}
                        <button type="button" data-testid="board-undo" disabled=move || !can_undo.get() on:click=move |_| {
                            if let Some(t) = ops.with_untracked(|o| undo_target(o, phase.get_untracked(), &device.get_untracked())) { push(phase.get_untracked(), Action::Undo { target: t }) }
                        }>"Deshacer"</button>
                        <button type="button" data-testid="board-redo" disabled=move || !can_redo.get() on:click=move |_| {
                            if let Some(t) = ops.with_untracked(|o| redo_target(o, phase.get_untracked(), &device.get_untracked())) { push(phase.get_untracked(), Action::Redo { target: t }) }
                        }>"Rehacer"</button>
                        <button type="button" data-testid="board-erase" disabled=move || !has_drawings.get() on:click=move |_| push(phase.get_untracked(), Action::Erase)>"Borrar"</button>
                        <button type="button" data-testid="board-tray" disabled=move || !selected.get().is_some_and(on_field) on:click=move |_| {
                            if let Some(t) = selected.get_untracked() { push(phase.get_untracked(), Action::Tray { team: t }) }
                        }>"Bandeja"</button>
                        <button type="button" data-testid="board-reset" on:click=move |_| {
                            if browser::confirm("¿Reiniciar esta fase del board? Se quitan robots, rutas y trazos.") { push(phase.get_untracked(), Action::Reset) }
                        }>"Reiniciar"</button>
                        <button type="button" data-testid="board-zoom" on:click=move |_| full.update(|f| *f = !*f)>{move || if full.get() { "Cerrar" } else { "Ampliar" }}</button>
                    </div>
                    <div class="panel-row"><h4 class="panel-title">"Robots"</h4><span class="hint">"Toca uno y luego la cancha"</span></div>
                    {move || {
                        let (r, b) = teams.get();
                        if r.is_empty() && b.is_empty() {
                            view! { <TeamsForm on_save=Callback::new(move |(r, b): (Vec<u32>, Vec<u32>)| push(Phase::Auto, Action::Teams { red: r, blue: b })) /> }.into_any()
                        } else {
                            view! { <div class="robot-chips">{r.iter().map(|t| (*t, Side::Red)).chain(b.iter().map(|t| (*t, Side::Blue))).map(|(t, side)| view! {
                                <button type="button" data-testid=format!("robot-{t}")
                                    class=move || format!("robot-chip {} {} {}", if side == Side::Red { "red" } else { "blue" }, if selected.get() == Some(t) { "sel" } else { "" }, if on_field(t) { "placed" } else { "" })
                                    on:click=move |_| selected.set(Some(t))>{t}{move || on_field(t).then_some(" ✓")}</button>
                            }).collect_view()}</div> }.into_any()
                        }
                    }}
                    <div class="tentative" data-testid="board-tentative">
                        <span class="panel-title" title="Suma de OPR de temporada">"Resultado tentativo"</span>
                        <span class="score red">{move || total(Side::Red)}</span>"–"<span class="score blue">{move || total(Side::Blue)}</span>
                    </div>
                    <h4 class="panel-title">"Equipos"</h4>
                    <div class="robot-cards">
                        {move || {
                            let (r, b) = teams.get();
                            r.iter().map(|t| (*t, Side::Red)).chain(b.iter().map(|t| (*t, Side::Blue))).map(|(t, side)| {
                                let sm = summaries.with(|x| x.iter().find(|x| x.team_number == t).cloned());
                                let so = sm.as_ref().and_then(|x| x.season_opr);
                                view! {
                                    <div class=if side == Side::Red { "robot-card red" } else { "robot-card blue" } data-testid=format!("card-{t}")>
                                        <b>{t}</b>
                                        <span class="rc-name" data-testid=format!("card-name-{t}")>{sm.as_ref().map(|x| x.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| "sin nombre".into())}</span>
                                        <div class="kv">
                                            <div><span>"RANK"</span><b>{match so.as_ref().and_then(|o| o.world_rank) { Some(r) => format!("#{r}").into_any(), None => view! { <span class="none">"sin dato"</span> }.into_any() }}</b></div>
                                            <div><span>"OPR"</span><b>{fmt1(so.as_ref().map(|o| o.tot), "sin dato")}</b></div>
                                            <div><span>"AUTO"</span><b>{fmt1(so.as_ref().map(|o| o.auto), "sin dato")}</b></div>
                                            <div><span>"TELEOP"</span><b>{fmt1(so.as_ref().map(|o| o.dc), "sin dato")}</b></div>
                                            <div><span>"ENDGAME"</span><b>{fmt1(so.as_ref().map(|o| o.eg), "sin dato")}</b></div>
                                            <div><span>"TIPS"</span><b>{fmt1(tips(t), "sin scout")}</b></div>
                                        </div>
                                        <p class="rc-scout" data-testid=format!("card-scout-{t}")>{match sm.as_ref().filter(|x| x.scouted > 0) {
                                            Some(x) => format!("Scouting: EPA {:.1} · acierto {} · {} m", x.epa.unwrap_or(0.0), x.accuracy.map(|a| format!("{:.0} %", a * 100.0)).unwrap_or_else(|| "sin tiros".into()), x.scouted),
                                            None => "Sin scouting todavía".into(),
                                        }}</p>
                                    </div>
                                }
                            }).collect_view()
                        }}
                    </div>
                    <p class="muted small">"RANK = rank mundial de FTCScout. TIPS = promedio de nuestro scouting. En AUTO, el cuadro punteado es la casilla de inicio que más ha usado el robot."</p>
                </aside>
            </div>
        </section>
    }
}

fn request_frame(f: impl Fn() + 'static) {
    let cb = wasm_bindgen::closure::Closure::once_into_js(f);
    let _ = browser::window().request_animation_frame(cb.unchecked_ref());
}

#[component]
fn TeamsForm(on_save: Callback<(Vec<u32>, Vec<u32>)>) -> impl IntoView {
    let vals: [RwSignal<String>; 4] = std::array::from_fn(|_| RwSignal::new(String::new()));
    let parse = move |i: usize| vals[i].get_untracked().trim().parse::<u32>().ok();
    view! {
        <div class="teams-form">
            <p class="muted small">"El calendario no tiene este partido. Escribe los 4 equipos:"</p>
            {(0..4).map(|i| view! {
                <input data-testid=format!("board-team-{i}") inputmode="numeric" placeholder=if i < 2 { "Rojo" } else { "Azul" }
                    class=if i < 2 { "red" } else { "blue" } prop:value=move || vals[i].get() on:input=move |ev| vals[i].set(event_target_value(&ev)) />
            }).collect_view()}
            <button type="button" class="primary" data-testid="board-teams-save" on:click=move |_| {
                let red: Vec<u32> = [0, 1].into_iter().filter_map(parse).collect();
                let blue: Vec<u32> = [2, 3].into_iter().filter_map(parse).collect();
                if !red.is_empty() || !blue.is_empty() { on_save.run((red, blue)) }
            }>"Usar estos equipos"</button>
        </div>
    }
}

/// Draw times (ms) of the last frames, for the fps check in the browser tests.
#[wasm_bindgen::prelude::wasm_bindgen(js_name = boardFrames)]
pub fn board_frames() -> Vec<f64> {
    FRAMES.with(|f| f.borrow().clone())
}

/// JSON of what the board showed last (robots, paths, strokes, CELL state).
#[wasm_bindgen::prelude::wasm_bindgen(js_name = boardState)]
pub fn board_state() -> String {
    LAST.with(|l| l.borrow().clone())
}
