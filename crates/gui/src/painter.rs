//! Piel de 1995: paleta, biseles 3D, LED, smiley y sprites, todo en unidades 1x.

use buscaminas_core::DisplayState;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Stroke, Vec2};

/// Paleta clásica de Windows 95.
pub mod palette {
    use super::Color32;

    pub const SILVER: Color32 = Color32::from_rgb(0xc0, 0xc0, 0xc0);
    pub const LIGHT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
    pub const DARK: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);
    pub const BLACK: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
    pub const RED: Color32 = Color32::from_rgb(0xff, 0x00, 0x00);
    pub const LED_BG: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
    pub const LED_FG: Color32 = Color32::from_rgb(0xff, 0x00, 0x00);
    pub const SMILEY_FACE: Color32 = Color32::from_rgb(0xff, 0xe0, 0x00);
    pub const GRID: Color32 = Color32::from_rgb(0x80, 0x80, 0x80);

    /// Los 8 colores clásicos de números (índice = número - 1).
    pub const NUMBER_COLORS: [Color32; 8] = [
        Color32::from_rgb(0x00, 0x00, 0xff), // 1 azul
        Color32::from_rgb(0x00, 0x80, 0x00), // 2 verde
        Color32::from_rgb(0xff, 0x00, 0x00), // 3 rojo
        Color32::from_rgb(0x00, 0x00, 0x80), // 4 azul marino
        Color32::from_rgb(0x80, 0x00, 0x00), // 5 granate
        Color32::from_rgb(0x00, 0x80, 0x80), // 6 teal
        Color32::from_rgb(0x00, 0x00, 0x00), // 7 negro
        Color32::from_rgb(0x80, 0x80, 0x80), // 8 gris
    ];
}

/// Tamaño base de celda (1x).
pub const CELL: f32 = 16.0;

/// Tamaño de la fuente pixel (1x).
pub const FONT_SIZE: f32 = 8.0;

/// Fuente pixel de la app (la familia viene del override del estilo).
pub fn pixel_font() -> FontId {
    FontId::proportional(FONT_SIZE)
}

/// Bisel 3D de 1 px. `sunken` true = hundido (arriba/izq oscuro).
pub fn bevel_1(painter: &egui::Painter, rect: Rect, fill: Color32, sunken: bool) {
    let (tl, br) = if sunken {
        (palette::DARK, palette::LIGHT)
    } else {
        (palette::LIGHT, palette::DARK)
    };
    painter.rect_filled(rect, 0.0, fill);
    painter.hline(rect.min.x..=rect.max.x, rect.min.y, Stroke::new(1.0, tl));
    painter.hline(
        rect.min.x..=rect.max.x,
        rect.max.y - 1.0,
        Stroke::new(1.0, br),
    );
    painter.vline(rect.min.x, rect.min.y..=rect.max.y, Stroke::new(1.0, tl));
    painter.vline(
        rect.max.x - 1.0,
        rect.min.y..=rect.max.y,
        Stroke::new(1.0, br),
    );
}

/// Marco 3D de 2 px (borde clásico de la ventana del tablero).
pub fn frame_2(painter: &egui::Painter, rect: Rect, fill: Color32, sunken: bool) {
    painter.rect_filled(rect, 0.0, fill);
    let (outer, inner) = if sunken {
        (palette::DARK, palette::BLACK)
    } else {
        (palette::LIGHT, palette::DARK)
    };
    let (outer_br, inner_br) = if sunken {
        (palette::LIGHT, palette::SILVER)
    } else {
        (palette::BLACK, palette::LIGHT)
    };
    // Arriba/izquierda.
    painter.hline(rect.min.x..=rect.max.x, rect.min.y, Stroke::new(1.0, outer));
    painter.hline(
        rect.min.x..=rect.max.x,
        rect.min.y + 1.0,
        Stroke::new(1.0, inner),
    );
    painter.vline(rect.min.x, rect.min.y..=rect.max.y, Stroke::new(1.0, outer));
    painter.vline(
        rect.min.x + 1.0,
        rect.min.y..=rect.max.y,
        Stroke::new(1.0, inner),
    );
    // Abajo/derecha.
    painter.hline(
        rect.min.x..=rect.max.x,
        rect.max.y - 1.0,
        Stroke::new(1.0, outer_br),
    );
    painter.hline(
        rect.min.x..=rect.max.x,
        rect.max.y - 2.0,
        Stroke::new(1.0, inner_br),
    );
    painter.vline(
        rect.max.x - 1.0,
        rect.min.y..=rect.max.y,
        Stroke::new(1.0, outer_br),
    );
    painter.vline(
        rect.max.x - 2.0,
        rect.min.y..=rect.max.y,
        Stroke::new(1.0, inner_br),
    );
}

/// Contador LED rojo de 3 dígitos (2 dígitos para negativos).
pub fn led(painter: &egui::Painter, rect: Rect, value: i32) {
    bevel_1(painter, rect, palette::LED_BG, true);
    let mut s = value.to_string();
    if s.len() > 3 {
        s = "999".to_owned();
    }
    if value >= 0 {
        while s.len() < 3 {
            s.insert(0, '0');
        }
    }
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        s,
        pixel_font(),
        palette::LED_FG,
    );
}

/// Estados de la carita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmileyState {
    /// : )  — en espera o jugando.
    Neutral,
    /// o    — ratón pulsado sobre el tablero.
    Pressed,
    /// x_x  — derrota.
    Dead,
    /// gafas — victoria.
    Cool,
}

/// El botón del smiley (bisel saliente + carita amarilla).
pub fn smiley(painter: &egui::Painter, rect: Rect, state: SmileyState) {
    bevel_1(painter, rect, palette::SILVER, false);
    let center = rect.center();
    let r = rect.height() / 2.0 - 2.0;
    painter.circle_filled(center, r, palette::SMILEY_FACE);

    let eye_dx = r * 0.45;
    let eye_y = center.y - r * 0.3;
    let eye_l = Pos2::new(center.x - eye_dx, eye_y);
    let eye_r = Pos2::new(center.x + eye_dx, eye_y);
    let black = palette::BLACK;

    match state {
        SmileyState::Neutral | SmileyState::Pressed | SmileyState::Cool => {}
        SmileyState::Dead => {
            // Ojos en X.
            let d = r * 0.25;
            for eye in [eye_l, eye_r] {
                painter.line(
                    vec![
                        Pos2::new(eye.x - d, eye.y - d),
                        Pos2::new(eye.x + d, eye.y + d),
                    ],
                    Stroke::new(1.5, black),
                );
                painter.line(
                    vec![
                        Pos2::new(eye.x - d, eye.y + d),
                        Pos2::new(eye.x + d, eye.y - d),
                    ],
                    Stroke::new(1.5, black),
                );
            }
        }
    }

    match state {
        SmileyState::Neutral => {
            for eye in [eye_l, eye_r] {
                painter.rect_filled(Rect::from_center_size(eye, Vec2::new(1.5, 2.5)), 0.0, black);
            }
            // Sonrisa: arco inferior.
            let mut pts = Vec::new();
            for i in 0..=8 {
                let a = std::f32::consts::PI * (0.2 + 0.6 * i as f32 / 8.0);
                pts.push(Pos2::new(
                    center.x + (r * 0.55) * (-a.cos()),
                    center.y + r * 0.15 + (r * 0.55) * a.sin(),
                ));
            }
            painter.line(pts, Stroke::new(1.5, black));
        }
        SmileyState::Pressed => {
            for eye in [eye_l, eye_r] {
                painter.rect_filled(Rect::from_center_size(eye, Vec2::new(1.5, 2.5)), 0.0, black);
            }
            // Boca abierta "o".
            let mouth = Pos2::new(center.x, center.y + r * 0.35);
            painter.circle_filled(mouth, r * 0.22, black);
        }
        SmileyState::Dead => {
            // Bocaza hacia abajo.
            let mut pts = Vec::new();
            for i in 0..=8 {
                let a = std::f32::consts::PI * (0.2 + 0.6 * i as f32 / 8.0);
                pts.push(Pos2::new(
                    center.x - (r * 0.55) * a.cos(),
                    center.y + r * 0.5 - (r * 0.55) * a.sin(),
                ));
            }
            painter.line(pts, Stroke::new(1.5, black));
        }
        SmileyState::Cool => {
            // Gafas: banda negra sobre los ojos.
            let band_h = r * 0.4;
            let band =
                Rect::from_center_size(Pos2::new(center.x, eye_y), Vec2::new(r * 1.5, band_h));
            painter.rect_filled(band, 0.0, black);
            // Sonrisa.
            let mut pts = Vec::new();
            for i in 0..=8 {
                let a = std::f32::consts::PI * (0.2 + 0.6 * i as f32 / 8.0);
                pts.push(Pos2::new(
                    center.x - (r * 0.55) * a.cos(),
                    center.y + r * 0.15 + (r * 0.55) * a.sin(),
                ));
            }
            painter.line(pts, Stroke::new(1.5, black));
        }
    }
}

/// Sprite de bandera (minera) dentro de una celda.
pub fn flag(painter: &egui::Painter, rect: Rect) {
    let cx = rect.center().x;
    let pole_top = rect.min.y + rect.height() * 0.18;
    let pole_bot = rect.max.y - rect.height() * 0.22;
    painter.line(
        vec![Pos2::new(cx, pole_top), Pos2::new(cx, pole_bot)],
        Stroke::new(1.5, palette::BLACK),
    );
    // Triángulo rojo.
    painter.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(cx + 1.0, pole_top),
            Pos2::new(cx + 1.0, pole_top + rect.height() * 0.32),
            Pos2::new(cx + rect.width() * 0.5, pole_top + rect.height() * 0.16),
        ],
        palette::RED,
        egui::Stroke::NONE,
    ));
    // Base.
    let base = Rect::from_center_size(Pos2::new(cx, pole_bot), Vec2::new(rect.width() * 0.4, 2.0));
    painter.rect_filled(base, 0.0, palette::BLACK);
}

/// Sprite de mina (esfera con púas) dentro de una celda.
pub fn mine(painter: &egui::Painter, rect: Rect) {
    let c = rect.center();
    let r = rect.width() * 0.3;
    painter.circle_filled(c, r, palette::BLACK);
    // Púas: cruz y diagonales.
    let d = rect.width() * 0.42;
    let stroke = Stroke::new(1.5, palette::BLACK);
    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0), (0.707, 0.707), (-0.707, 0.707)] {
        let v = Pos2::new(dx, dy);
        painter.line(
            vec![
                Pos2::new(c.x - d * v.x, c.y - d * v.y),
                Pos2::new(c.x + d * v.x, c.y + d * v.y),
            ],
            stroke,
        );
    }
    // Brillo.
    painter.circle_filled(
        Pos2::new(c.x - r * 0.35, c.y - r * 0.35),
        r * 0.25,
        palette::LIGHT,
    );
}

/// Una celda completa según su estado de representación.
pub fn cell(painter: &egui::Painter, rect: Rect, ds: DisplayState) {
    match ds {
        DisplayState::Hidden => {
            bevel_1(painter, rect, palette::SILVER, false);
        }
        DisplayState::Flagged => {
            bevel_1(painter, rect, palette::SILVER, false);
            flag(painter, rect);
        }
        DisplayState::Zero => {
            revealed_base(painter, rect);
        }
        DisplayState::Number(n) => {
            revealed_base(painter, rect);
            let color = palette::NUMBER_COLORS[(n - 1) as usize];
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                (n as char)
                    .to_digit(10)
                    .map(|d| d.to_string())
                    .unwrap_or_default(),
                pixel_font(),
                color,
            );
        }
        DisplayState::Mine => {
            revealed_base(painter, rect);
            mine(painter, rect);
        }
        DisplayState::Exploded => {
            revealed_base(painter, rect);
            painter.rect_filled(rect, 0.0, palette::RED);
            mine(painter, rect);
        }
        DisplayState::WrongFlag => {
            revealed_base(painter, rect);
            mine(painter, rect);
            // X roja encima.
            let d = rect.width() * 0.32;
            let c = rect.center();
            let stroke = Stroke::new(1.5, palette::RED);
            painter.line(
                vec![Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
                stroke,
            );
            painter.line(
                vec![Pos2::new(c.x - d, c.y + d), Pos2::new(c.x + d, c.y - d)],
                stroke,
            );
        }
    }
}

/// Fondo de celda revelada: plata con rejilla de 1 px (arriba/izquierda).
fn revealed_base(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, 0.0, palette::SILVER);
    painter.hline(
        rect.min.x..=rect.max.x,
        rect.min.y,
        Stroke::new(1.0, palette::GRID),
    );
    painter.vline(
        rect.min.x,
        rect.min.y..=rect.max.y,
        Stroke::new(1.0, palette::GRID),
    );
}
