//! The BIOBUZZ field drawn on a canvas: shared by the board and the ally card.
//! Own drawing (not BoardBusters' art). Screen coordinates are 0..1, (0, 0) top-left.
//!
//! Pedro inches (red frame, from `tarjeta-aliado.json`): origin at the red corner on the
//! audience side, x toward the centre, y toward the back wall. On screen that is
//! `sx = 1 - y / F`, `sy = 1 - x / F` (F = 141.17 in): it puts the red LOADING ZONE
//! (x 0–11.5, y 94.5–117.2) on the bottom U and the red HIVE centre (x 57.8) on the red
//! CELL row, as the board already drew them. Blue is the same turned 180°.

use scouting_core::board::{Pt, Side};
use std::f64::consts::{PI, TAU};
use web_sys::CanvasRenderingContext2d;

pub const RED: &str = "#e5484d";
pub const BLUE: &str = "#3e8bff";
const RED_TEXT: &str = "#ff7a7e";
const BLUE_TEXT: &str = "#74aaff";
const RED_SOFT: &str = "rgba(229,72,77,0.16)";
const BLUE_SOFT: &str = "rgba(62,139,255,0.16)";
const GOLD: &str = "#f0b429";
pub const FIELD_IN: f32 = 141.17;

pub fn side_color(s: Side) -> &'static str {
    match s {
        Side::Red => RED,
        Side::Blue => BLUE,
    }
}

/// CELL boxes: (side, "ARRIBA" box?, x, y) in field units; CELL is the box size.
pub const CELLS: [(Side, bool, f32, f32); 4] = [
    (Side::Blue, true, 0.335, 0.335),
    (Side::Blue, false, 0.52, 0.335),
    (Side::Red, false, 0.335, 0.52),
    (Side::Red, true, 0.52, 0.52),
];
pub const CELL: f32 = 0.145;

pub fn cell_at(p: Pt) -> Option<(Side, bool)> {
    CELLS.iter().find(|(_, _, x, y)| p[0] >= *x && p[0] <= x + CELL && p[1] >= *y && p[1] <= y + CELL).map(|(s, up, _, _)| (*s, *up))
}

/// FLOWER positions on screen [supuesto: read from the BIOBUZZ field drawing].
const FLOWERS: [(f32, f32); 4] = [(0.333, 0.03), (0.97, 0.333), (0.03, 0.667), (0.667, 0.97)];

/// Pedro inches (red frame) to screen; `blue` turns it 180°.
pub fn pedro(x: f32, y: f32, blue: bool) -> Pt {
    let (x, y) = if blue { (FIELD_IN - x, FIELD_IN - y) } else { (x, y) };
    [1.0 - y / FIELD_IN, 1.0 - x / FIELD_IN]
}

/// Pedro heading (degrees, red frame) to a screen unit vector.
pub fn heading(deg: f32, blue: bool) -> (f64, f64) {
    let h = f64::from(if blue { deg + 180.0 } else { deg }).to_radians();
    (-h.sin(), -h.cos())
}

pub fn round_rect(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    ctx.begin_path();
    ctx.move_to(x + r, y);
    let _ = ctx.arc_to(x + w, y, x + w, y + h, r);
    let _ = ctx.arc_to(x + w, y + h, x, y + h, r);
    let _ = ctx.arc_to(x, y + h, x, y, r);
    let _ = ctx.arc_to(x, y, x + w, y, r);
    ctx.close_path();
}

fn label(ctx: &CanvasRenderingContext2d, w: f64, text: &str, x: f64, y: f64, color: &str, size: f64) {
    ctx.set_font(&format!("800 {}px -apple-system, 'Segoe UI', sans-serif", (w * size).round().max(8.0)));
    ctx.set_fill_style_str(color);
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    // Spaced caps, as the app's small labels.
    let spaced: String = text.chars().flat_map(|c| [c, '\u{200A}']).collect();
    let _ = ctx.fill_text(spaced.trim_end(), x, y);
}

/// A FLOWER: five petals around a dark centre, with a thin ring.
pub fn flower(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64) {
    ctx.set_fill_style_str("rgba(240,180,41,0.14)");
    ctx.begin_path();
    let _ = ctx.arc(x, y, r * 1.55, 0.0, TAU);
    ctx.fill();
    ctx.set_fill_style_str(GOLD);
    for i in 0..5 {
        let a = TAU * f64::from(i) / 5.0 - PI / 2.0;
        ctx.begin_path();
        let _ = ctx.ellipse(x + a.cos() * r * 0.62, y + a.sin() * r * 0.62, r * 0.5, r * 0.34, a, 0.0, TAU);
        ctx.fill();
    }
    ctx.set_fill_style_str("#1a1406");
    ctx.begin_path();
    let _ = ctx.arc(x, y, r * 0.36, 0.0, TAU);
    ctx.fill();
}

/// Field background: mats, walls, LOADING ZONEs, GARDENs, FLOWERs and the HIVE with
/// its four CELLs (each alliance's two connected); the active CELL of each side filled.
pub fn draw_field(ctx: &CanvasRenderingContext2d, w: f64, red_up: bool, blue_up: bool) {
    let px = |v: f32| f64::from(v) * w;
    ctx.set_fill_style_str("#060607");
    ctx.fill_rect(0.0, 0.0, w, w);
    // 6×6 mats, slightly alternating.
    for i in 0..6 {
        for j in 0..6 {
            ctx.set_fill_style_str(if (i + j) % 2 == 0 { "#0c0c0f" } else { "#09090b" });
            let s = w / 6.0;
            ctx.fill_rect(f64::from(i) * s, f64::from(j) * s, s, s);
        }
    }
    ctx.set_stroke_style_str("#25242a");
    ctx.set_line_width((w / 500.0).max(1.0));
    for i in 1..6 {
        let v = (w * f64::from(i) / 6.0).round() + 0.5;
        ctx.begin_path();
        ctx.move_to(v, 0.0);
        ctx.line_to(v, w);
        ctx.move_to(0.0, v);
        ctx.line_to(w, v);
        ctx.stroke();
    }
    // LOADING ZONE: the U at each alliance wall.
    let lz = |x0: f32, x1: f32, y0: f32, y1: f32, open_top: bool, c: &str, soft: &str| {
        ctx.set_fill_style_str(soft);
        ctx.fill_rect(px(x0), px(y0), px(x1 - x0), px(y1 - y0));
        ctx.set_stroke_style_str(c);
        ctx.set_line_width(w / 140.0);
        ctx.begin_path();
        if open_top {
            ctx.move_to(px(x0), px(y1));
            ctx.line_to(px(x0), px(y0));
            ctx.line_to(px(x1), px(y0));
            ctx.line_to(px(x1), px(y1));
        } else {
            ctx.move_to(px(x0), px(y0));
            ctx.line_to(px(x0), px(y1));
            ctx.line_to(px(x1), px(y1));
            ctx.line_to(px(x1), px(y0));
        }
        ctx.stroke();
    };
    lz(0.675, 0.825, 0.0, 0.08, false, BLUE, BLUE_SOFT);
    lz(0.175, 0.325, 0.92, 1.0, true, RED, RED_SOFT);
    label(ctx, w, "LOADING ZONE", px(0.75), px(0.105), BLUE_TEXT, 0.017);
    label(ctx, w, "LOADING ZONE", px(0.25), px(0.895), RED_TEXT, 0.017);
    // GARDEN strips [supuesto: position from the field drawing].
    ctx.set_fill_style_str(BLUE_SOFT);
    ctx.fill_rect(0.0, 0.0, px(0.035), px(0.165));
    ctx.set_fill_style_str(BLUE);
    ctx.fill_rect(0.0, 0.0, px(0.01), px(0.165));
    ctx.set_fill_style_str(RED_SOFT);
    ctx.fill_rect(px(0.965), px(0.835), px(0.035), px(0.165));
    ctx.set_fill_style_str(RED);
    ctx.fill_rect(px(0.99), px(0.835), px(0.01), px(0.165));
    for (x, y, rot, c) in [(0.022, 0.0825, -PI / 2.0, BLUE_TEXT), (0.978, 0.9175, PI / 2.0, RED_TEXT)] {
        ctx.save();
        let _ = ctx.translate(px(x), px(y));
        let _ = ctx.rotate(rot);
        label(ctx, w, "GARDEN", 0.0, 0.0, c, 0.016);
        ctx.restore();
    }
    // FLOWERs.
    for (x, y) in FLOWERS {
        flower(ctx, px(x), px(y), w / 52.0);
    }
    // HIVE: base, hub, and the two CELLs of each alliance joined.
    ctx.set_fill_style_str("#111014");
    round_rect(ctx, px(0.315), px(0.315), px(0.37), px(0.37), w / 60.0);
    ctx.fill();
    ctx.set_stroke_style_str("#34333a");
    ctx.set_line_width(w / 400.0);
    ctx.stroke();
    label(ctx, w, "HIVE", px(0.5), px(0.5), "#5d5c63", 0.014);
    for (side, y) in [(Side::Blue, 0.335 + CELL / 2.0), (Side::Red, 0.52 + CELL / 2.0)] {
        ctx.set_stroke_style_str(side_color(side));
        ctx.set_line_width(w / 160.0);
        ctx.begin_path();
        ctx.move_to(px(0.48), px(y));
        ctx.line_to(px(0.52), px(y));
        ctx.stroke();
    }
    for (side, up_box, x, y) in CELLS {
        let active = up_box == if side == Side::Red { red_up } else { blue_up };
        let c = side_color(side);
        round_rect(ctx, px(x), px(y), px(CELL), px(CELL), w / 90.0);
        ctx.set_fill_style_str(if active { c } else if side == Side::Red { "#1d0d0f" } else { "#0b1424" });
        ctx.fill();
        ctx.set_stroke_style_str(c);
        ctx.set_line_width(w / if active { 300.0 } else { 260.0 });
        ctx.stroke();
        let text_c = if active { "#000" } else if side == Side::Red { RED_TEXT } else { BLUE_TEXT };
        label(ctx, w, if up_box { "ARRIBA" } else { "ABAJO" }, px(x + CELL / 2.0), px(y + CELL / 2.0), text_c, 0.02);
    }
}

/// A robot square at a pose, with its intake direction and a number.
pub fn robot_at_pose(ctx: &CanvasRenderingContext2d, w: f64, at: Pt, dir: (f64, f64), color: &str, fill: &str, text: &str, size_in: f32) {
    let px = |v: f32| f64::from(v) * w;
    let half = px(size_in / FIELD_IN) / 2.0;
    let (cx, cy) = (px(at[0]), px(at[1]));
    let angle = dir.1.atan2(dir.0);
    ctx.save();
    let _ = ctx.translate(cx, cy);
    let _ = ctx.rotate(angle);
    round_rect(ctx, -half, -half, half * 2.0, half * 2.0, half / 4.0);
    ctx.set_fill_style_str(fill);
    ctx.fill();
    ctx.set_stroke_style_str(color);
    ctx.set_line_width(w / 220.0);
    ctx.stroke();
    // Intake side: a bar on the front.
    ctx.set_fill_style_str(color);
    ctx.fill_rect(half - w / 160.0, -half * 0.7, w / 160.0, half * 1.4);
    ctx.restore();
    ctx.set_font(&format!("800 {}px -apple-system, 'Segoe UI', sans-serif", (w / 38.0).round()));
    ctx.set_fill_style_str("#F9FEFC");
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    let _ = ctx.fill_text(text, cx, cy);
}
