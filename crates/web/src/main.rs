//! HighAltitude scouting app (Leptos, WebAssembly).

mod ally;
mod analysis;
mod app;
mod board;
mod browser;
mod capture;
mod db;
mod field;
mod fields;
mod icons;
mod net;
mod perf;
mod picklist;
mod pit;
mod settings;
mod state;
mod sync;
mod transfer;

fn register_service_worker() {
    if let Ok(sw) = js_sys::Reflect::get(&browser::window().navigator(), &"serviceWorker".into()) {
        if !sw.is_undefined() {
            let sw: web_sys::ServiceWorkerContainer = wasm_bindgen::JsCast::unchecked_into(sw);
            let _ = sw.register("sw.js");
        }
    }
}

fn main() {
    console_error_panic_hook::set_once();
    register_service_worker();
    leptos::mount::mount_to_body(app::App);
}
