//! Icono de la ventana (smiley 95 en 32x32 RGBA embebido).

use std::sync::Arc;

use eframe::egui::{IconData, ViewportBuilder};

static ICON: &[u8] = include_bytes!("../assets/icon/smiley-32.rgba");

/// Añade el icono a la ventana.
pub fn apply(builder: ViewportBuilder) -> ViewportBuilder {
    let icon = IconData {
        rgba: ICON.to_vec(),
        width: 32,
        height: 32,
    };
    builder.with_icon(Arc::new(icon))
}
