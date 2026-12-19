//! Inline SVG icons (24×24, stroke = currentColor). Drawn for this app; no network, no font.

use leptos::prelude::*;

fn path(name: &str) -> &'static str {
    match name {
        "match" => r#"<rect x="5" y="4" width="14" height="17" rx="2"/><path d="M9 4V3h6v1"/><path d="M9 10h6M9 14h6M9 18h3"/>"#,
        "board" => r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M12 3v18M3 12h18"/><circle cx="7.5" cy="7.5" r="1.5"/><path d="M15 16.5l2.5-2.5"/>"#,
        "pit" => r#"<path d="M14.7 6.3a4 4 0 0 0-5.4 5.2L3.6 17.2a1.6 1.6 0 0 0 2.2 2.2l5.7-5.7a4 4 0 0 0 5.2-5.4l-2.4 2.4-2.1-.5-.5-2.1z"/>"#,
        "transfer" => r#"<path d="M7 4v14M3.5 14.5L7 18l3.5-3.5"/><path d="M17 20V6M13.5 9.5L17 6l3.5 3.5"/>"#,
        "analysis" => r#"<path d="M4 20h16"/><rect x="5.5" y="11" width="3" height="7" rx=".5"/><rect x="10.5" y="6" width="3" height="12" rx=".5"/><rect x="15.5" y="13" width="3" height="5" rx=".5"/>"#,
        "picklist" => r#"<path d="M10 6h10M10 12h10M10 18h10"/><path d="M4 5l1.2-1V8"/><path d="M3.8 11.2a1.2 1.2 0 1 1 2 1L3.8 14h2.4"/><path d="M3.8 16.4h2.2l-1.2 1.4a1.1 1.1 0 1 1-1 1.6"/>"#,
        "settings" => r#"<circle cx="12" cy="12" r="3"/><path d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4M5.5 5.5l1.7 1.7M16.8 16.8l1.7 1.7M5.5 18.5l1.7-1.7M16.8 7.2l1.7-1.7"/>"#,
        "plus" => r#"<path d="M12 5v14M5 12h14"/>"#,
        "minus" => r#"<path d="M5 12h14"/>"#,
        "wifi" => r#"<path d="M2.5 9a14 14 0 0 1 19 0M5.5 12.5a9.5 9.5 0 0 1 13 0M8.5 16a5 5 0 0 1 7 0"/><circle cx="12" cy="19.2" r="1" fill="currentColor"/>"#,
        "wifi-off" => r#"<path d="M3 3l18 18"/><path d="M8.5 16a5 5 0 0 1 7 0M5.5 12.5a9.5 9.5 0 0 1 4.3-2.4M2.5 9a14 14 0 0 1 4.1-2.6M14.6 10.2a9.5 9.5 0 0 1 3.9 2.3M11 5.1A14 14 0 0 1 21.5 9"/><circle cx="12" cy="19.2" r="1" fill="currentColor"/>"#,
        "cloud" => r#"<path d="M7 18a4.5 4.5 0 0 1-.6-9 6 6 0 0 1 11.4 1.6A3.8 3.8 0 0 1 17.5 18z"/>"#,
        "trophy" => r#"<path d="M8 4h8v5a4 4 0 0 1-8 0z"/><path d="M8 6H5a3 3 0 0 0 3 4M16 6h3a3 3 0 0 1-3 4"/><path d="M12 13v4M8.5 20h7M10 17h4"/>"#,
        "calendar" => r#"<rect x="3.5" y="5" width="17" height="15" rx="2"/><path d="M3.5 10h17M8 3v4M16 3v4"/>"#,
        "flag" => r#"<path d="M5 21V4M5 4h11l-2 4 2 4H5"/>"#,
        "card" => r#"<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M7 15l3-4 3 2.5 4-5"/>"#,
        "close" => r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
        "search" => r#"<circle cx="11" cy="11" r="6"/><path d="M20 20l-4.5-4.5"/>"#,
        "alert" => r#"<path d="M12 3.5l9.5 16.5h-19z"/><path d="M12 10v4.5"/><circle cx="12" cy="17.2" r=".9" fill="currentColor"/>"#,
        "check" => r#"<path d="M5 12.5l4.5 4.5L19 7.5"/>"#,
        "flower" => r#"<circle cx="12" cy="12" r="2.6"/><circle cx="12" cy="6.2" r="2.6"/><circle cx="12" cy="17.8" r="2.6"/><circle cx="6.2" cy="12" r="2.6"/><circle cx="17.8" cy="12" r="2.6"/>"#,
        _ => "",
    }
}

/// `<span class="ico">` holding one SVG icon; decorative (aria-hidden).
pub fn icon(name: &str) -> impl IntoView {
    let svg = format!(
        r#"<svg viewBox="0 0 24 24" width="1em" height="1em" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">{}</svg>"#,
        path(name)
    );
    view! { <span class="ico" aria-hidden="true" inner_html=svg></span> }
}
