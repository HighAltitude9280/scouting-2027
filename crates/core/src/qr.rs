//! QR images for one payload, as SVG (the web app shows it as an <img> data URL).

use qrcode::render::svg;
use qrcode::{EcLevel, QrCode};

/// SVG of a QR with error correction M, at least `size` px square.
pub fn qr_svg(payload: &str, size: u32) -> Result<String, String> {
    let code = QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::M).map_err(|e| format!("QR: {e}"))?;
    Ok(code
        .render::<svg::Color>()
        .min_dimensions(size, size)
        .quiet_zone(true)
        .dark_color(svg::Color("#000000"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

/// `data:` URL for an `<img>`.
pub fn qr_data_url(payload: &str, size: u32) -> Result<String, String> {
    let svg = qr_svg(payload, size)?;
    let mut out = String::from("data:image/svg+xml;utf8,");
    for c in svg.chars() {
        match c {
            '#' => out.push_str("%23"),
            '%' => out.push_str("%25"),
            '<' => out.push_str("%3C"),
            '>' => out.push_str("%3E"),
            '"' => out.push('\''),
            '\n' => {}
            _ => out.push(c),
        }
    }
    Ok(out)
}
