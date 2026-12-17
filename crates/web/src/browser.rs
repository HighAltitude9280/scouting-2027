//! Thin wrappers over browser APIs (no reactive state here).

use js_sys::{Array, Promise};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, BlobPropertyBag, File, HtmlAnchorElement, HtmlCanvasElement, HtmlImageElement, Url};

pub fn window() -> web_sys::Window {
    web_sys::window().expect("window")
}

pub fn document() -> web_sys::Document {
    window().document().expect("document")
}

pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

pub fn iso_now() -> String {
    scouting_core::records::iso_from_ms(now_ms())
}

pub fn uuid() -> String {
    window().crypto().map(|c| c.random_uuid()).unwrap_or_else(|_| format!("id-{}-{}", now_ms(), js_sys::Math::random()))
}

pub fn online() -> bool {
    window().navigator().on_line()
}

pub fn confirm(msg: &str) -> bool {
    window().confirm_with_message(msg).unwrap_or(false)
}

/// Serde value -> JS value through JSON (keeps `null`, like the TypeScript app).
pub fn to_js<T: serde::Serialize>(v: &T) -> JsValue {
    js_sys::JSON::parse(&serde_json::to_string(v).expect("serializes")).expect("valid JSON")
}

pub fn from_js<T: serde::de::DeserializeOwned>(v: &JsValue) -> Option<T> {
    let s: String = js_sys::JSON::stringify(v).ok()?.into();
    serde_json::from_str(&s).ok()
}

/// Saves `text` as a file download.
pub fn download(name: &str, text: &str, mime: &str) {
    let parts = Array::of1(&JsValue::from_str(text));
    let opts = BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = Blob::new_with_str_sequence_and_options(&parts, &opts) else { return };
    let Ok(url) = Url::create_object_url_with_blob(&blob) else { return };
    let a: HtmlAnchorElement = document().create_element("a").unwrap().unchecked_into();
    a.set_href(&url);
    a.set_download(name);
    let body = document().body().unwrap();
    let _ = body.append_child(&a);
    a.click();
    a.remove();
    let cb = Closure::once_into_js(move || {
        let _ = Url::revoke_object_url(&url);
    });
    let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 1000);
}

pub async fn file_text(f: &File) -> Result<String, String> {
    let v = JsFuture::from(f.text()).await.map_err(|_| "No se pudo leer el archivo".to_string())?;
    v.as_string().ok_or_else(|| "No se pudo leer el archivo".into())
}

/// Downscales a photo to at most `max` px on its long side, as a JPEG data URL.
pub async fn downscale(f: &File, max: f64) -> Result<String, String> {
    let fail = || "No se pudo leer la foto".to_string();
    let url = Url::create_object_url_with_blob(f).map_err(|_| fail())?;
    let img = HtmlImageElement::new().map_err(|_| fail())?;
    let loaded = Promise::new(&mut |resolve, reject| {
        img.set_onload(Some(&resolve));
        img.set_onerror(Some(&reject));
    });
    img.set_src(&url);
    let res = JsFuture::from(loaded).await;
    let _ = Url::revoke_object_url(&url);
    res.map_err(|_| fail())?;
    let (w, h) = (f64::from(img.natural_width()), f64::from(img.natural_height()));
    let scale = (max / w.max(h)).min(1.0);
    let canvas: HtmlCanvasElement = document().create_element("canvas").unwrap().unchecked_into();
    canvas.set_width((w * scale).round() as u32);
    canvas.set_height((h * scale).round() as u32);
    let ctx: web_sys::CanvasRenderingContext2d = canvas.get_context("2d").ok().flatten().ok_or_else(fail)?.unchecked_into();
    ctx.draw_image_with_html_image_element_and_dw_and_dh(&img, 0.0, 0.0, f64::from(canvas.width()), f64::from(canvas.height()))
        .map_err(|_| fail())?;
    canvas.to_data_url_with_type_and_encoder_options("image/jpeg", &JsValue::from_f64(0.8)).map_err(|_| fail())
}

/// `2026-12-18-10-05` for file names.
pub fn stamp() -> String {
    iso_now()[..16].replace([':', 'T'], "-")
}

pub async fn sleep_ms(ms: u32) {
    gloo_timers::future::TimeoutFuture::new(ms).await;
}
