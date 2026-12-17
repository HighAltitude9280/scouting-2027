//! Speed measurements for the F5 goal, readable on the iPad itself:
//! time to open, tap-to-paint latency, and board frame times while drawing.

use std::cell::{Cell, RefCell};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::browser;

thread_local! {
    static OPEN_MS: Cell<f64> = const { Cell::new(f64::NAN) };
    static TAPS: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    static GAPS: RefCell<Vec<f64>> = const { RefCell::new(Vec::new()) };
    static DRAWING: Cell<bool> = const { Cell::new(false) };
}

fn now() -> f64 {
    browser::window().performance().map(|p| p.now()).unwrap_or(0.0)
}

fn keep(v: &RefCell<Vec<f64>>, x: f64) {
    let mut v = v.borrow_mut();
    v.push(x);
    if v.len() > 500 {
        v.drain(..250);
    }
}

/// Call once the first screen is on: time since the navigation started.
pub fn mark_open() {
    OPEN_MS.with(|o| o.set(now()));
}

/// Measures every tap: from the click event to the frame painted after it
/// (a timeout queued in the next animation frame runs after that paint).
pub fn watch_taps() {
    let cb = Closure::<dyn Fn(web_sys::Event)>::new(move |ev: web_sys::Event| {
        let t = ev.time_stamp();
        let after = Closure::once_into_js(move || {
            let done = Closure::once_into_js(move || TAPS.with(|v| keep(v, now() - t)));
            let _ = browser::window().set_timeout_with_callback(done.unchecked_ref());
        });
        let _ = browser::window().request_animation_frame(after.unchecked_ref());
    });
    let opts = web_sys::AddEventListenerOptions::new();
    opts.set_capture(true);
    opts.set_passive(true);
    let _ = browser::window().add_event_listener_with_callback_and_add_event_listener_options("click", cb.as_ref().unchecked_ref(), &opts);
    cb.forget();
}

type FrameCallback = Closure<dyn Fn(f64)>;

thread_local! {
    static LAST_FRAME: Cell<f64> = const { Cell::new(f64::NAN) };
    /// One animation-frame callback, made once and reused for every gesture.
    static LOOP: RefCell<Option<FrameCallback>> = const { RefCell::new(None) };
}

fn next_frame() {
    LOOP.with(|l| {
        if let Some(cb) = l.borrow().as_ref() {
            let _ = browser::window().request_animation_frame(cb.as_ref().unchecked_ref());
        }
    });
}

/// Records the time between frames while a board gesture lasts.
pub fn gesture_start() {
    if DRAWING.with(|d| d.replace(true)) {
        return;
    }
    LAST_FRAME.with(|l| l.set(f64::NAN));
    LOOP.with(|l| {
        l.borrow_mut().get_or_insert_with(|| {
            Closure::new(|t: f64| {
                if !DRAWING.with(Cell::get) {
                    return;
                }
                let last = LAST_FRAME.with(|l| l.replace(t));
                if !last.is_nan() {
                    GAPS.with(|v| keep(v, t - last));
                }
                next_frame();
            })
        });
    });
    next_frame();
}

pub fn gesture_end() {
    DRAWING.with(|d| d.set(false));
}

fn p95(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    Some(s[((s.len() as f64 * 0.95) as usize).min(s.len() - 1)])
}

fn median(v: &[f64]) -> Option<f64> {
    if v.is_empty() {
        return None;
    }
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    Some(s[s.len() / 2])
}

pub struct Report {
    pub lines: Vec<(String, String, Option<bool>)>,
}

/// The three goals of the plan with what this device measured.
pub fn report() -> Report {
    let open = OPEN_MS.with(Cell::get);
    let taps = TAPS.with(|v| v.borrow().clone());
    let gaps = GAPS.with(|v| v.borrow().clone());
    let draws = crate::board::board_frames();
    let ms = |x: Option<f64>| x.map(|x| format!("{x:.1} ms")).unwrap_or_else(|| "sin datos".into());
    let mut lines = vec![
        ("Abrir (meta < 1000 ms)".into(), if open.is_nan() { "sin datos".into() } else { format!("{open:.0} ms") }, (!open.is_nan()).then_some(open < 1000.0)),
        (format!("Toque → pantalla, p95 de {} toques (meta < 50 ms)", taps.len()), ms(p95(&taps)), p95(&taps).map(|x| x < 50.0)),
    ];
    let fps = median(&gaps).map(|g| 1000.0 / g);
    lines.push((
        format!("Board: tiempo entre cuadros al trazar, p95 de {} (meta ≤ 17.5 ms = 60 fps)", gaps.len()),
        format!("{} · {}", ms(p95(&gaps)), fps.map(|f| format!("{f:.0} fps")).unwrap_or_default()),
        p95(&gaps).map(|x| x <= 17.5),
    ));
    lines.push((format!("Board: tiempo de dibujo, p95 de {}", draws.len()), ms(p95(&draws)), None));
    let ua = browser::window().navigator().user_agent().unwrap_or_default();
    lines.push(("Dispositivo".into(), ua, None));
    Report { lines }
}

pub fn report_text() -> String {
    report()
        .lines
        .iter()
        .map(|(k, v, ok)| format!("{} {k}: {v}", match ok { Some(true) => "✅", Some(false) => "❌", None => "·" }))
        .collect::<Vec<_>>()
        .join("\n")
}
