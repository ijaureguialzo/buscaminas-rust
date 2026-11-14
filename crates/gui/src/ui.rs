//! Menú en ventana (Juego/Ayuda) y diálogos clásicos, todo en castellano.

use buscaminas_core::Difficulty;
use eframe::egui::{self, Align2, Color32, PointerButton, Rect, Stroke, Vec2};

use crate::i18n;
use crate::painter;

/// Ancho de un glifo de la fuente pixel (8x8).
const GLYPH: f32 = 8.0;
const ITEM_H: f32 = 16.0;

/// Alto de la barra de menú (1x).
pub const MENU_H: f32 = 20.0;

/// Pintor en capa por encima (el panel del tablero ocupe la capa base).
fn menu_painter(ui: &egui::Ui) -> egui::Painter {
    let mut p = ui.painter_at(ui.max_rect());
    p.set_layer_id(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("menu_top"),
    ));
    p
}

/// Acciones que el menú y los diálogos pueden emitir.
#[derive(Debug, Clone, PartialEq)]
pub enum MenuAction {
    NewGame,
    Difficulty(Difficulty),
    OpenCustom,
    ToggleMute,
    OpenAbout,
    OpenHowTo,
    Exit,
    CustomAccepted((usize, usize, usize)),
    DialogDismissed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    Juego,
    Ayuda,
}

#[derive(Debug, Clone, Default)]
pub struct CustomState {
    pub rows: String,
    pub cols: String,
    pub mines: String,
    pub error: bool,
    pub focus: Option<usize>,
}

#[derive(Debug, Clone)]
pub enum Dialog {
    Custom(CustomState),
    About,
    HowTo,
    NewRecord {
        difficulty: String,
        seconds: u32,
        prev: Option<u32>,
    },
}

/// Estado del menú y de los diálogos.
#[derive(Default)]
pub struct Menu {
    open: Option<Which>,
    action: Option<MenuAction>,
    pub dialog: Option<Dialog>,
    pub muted: bool,
}

impl Menu {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn take_action(&mut self) -> Option<MenuAction> {
        self.action.take()
    }

    pub fn dialog_open(&self) -> bool {
        self.dialog.is_some()
    }

    pub fn open_custom(&mut self) {
        self.dialog = Some(Dialog::Custom(CustomState::default()));
    }

    pub fn open_about(&mut self) {
        self.dialog = Some(Dialog::About);
    }

    pub fn open_howto(&mut self) {
        self.dialog = Some(Dialog::HowTo);
    }

    pub fn open_new_record(&mut self, difficulty: String, seconds: u32, prev: Option<u32>) {
        self.dialog = Some(Dialog::NewRecord {
            difficulty,
            seconds,
            prev,
        });
    }

    /// Dibuja la barra de menú y el desplegable abierto.
    pub fn install(&mut self, ui: &mut egui::Ui, win_w: f32, current_difficulty: Difficulty) {
        let painter0 = menu_painter(ui);
        let painter = &painter0;
        let input = ui.ctx().input(|i| i.clone());
        let bar = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(win_w, MENU_H));
        painter.rect_filled(bar, 0.0, painter::palette::SILVER);
        painter.hline(
            bar.min.x..=bar.max.x,
            bar.max.y - 1.0,
            Stroke::new(1.0, painter::palette::DARK),
        );

        // Etiquetas.
        let labels: [(&str, Which, f32); 2] = [
            (i18n::MENU_GAME, Which::Juego, 4.0),
            (i18n::MENU_HELP, Which::Ayuda, 4.0 + 5.0 * GLYPH + 12.0),
        ];
        for (text, which, x) in labels {
            let clean = text.trim_start_matches('&').replace('\t', " ");
            let w = clean.len() as f32 * GLYPH;
            let r = Rect::from_min_max(
                egui::pos2(x, (MENU_H - GLYPH) / 2.0),
                egui::pos2(x + w, (MENU_H + GLYPH) / 2.0),
            );
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                clean.as_str(),
                painter::pixel_font(),
                painter::palette::BLACK,
            );
            if input.pointer.button_clicked(PointerButton::Primary)
                && input.pointer.interact_pos().is_some_and(|p| r.contains(p))
            {
                self.open = Some(which);
                self.action = None;
            }
        }

        if self.open.is_some() {
            // Cerrar al hacer click fuera.
            if input.pointer.button_clicked(PointerButton::Primary) {
                let p = input.pointer.interact_pos();
                let outside = p.is_some_and(|p| {
                    let in_juego = self.dropdown_rect(Which::Juego, 4.0, win_w).contains(p);
                    let in_ayuda = self
                        .dropdown_rect(Which::Ayuda, 4.0 + 5.0 * GLYPH + 12.0, win_w)
                        .contains(p);
                    !in_juego && !in_ayuda
                });
                let in_label = labels.iter().any(|(text, which, x)| {
                    self.open == Some(*which)
                        && input.pointer.interact_pos().is_some_and(|p| {
                            let w = text.len() as f32 * GLYPH;
                            Rect::from_min_max(
                                egui::pos2(*x, (MENU_H - GLYPH) / 2.0),
                                egui::pos2(*x + w, (MENU_H + GLYPH) / 2.0),
                            )
                            .contains(p)
                        })
                });
                if outside && !in_label {
                    self.open = None;
                    self.action = None;
                }
            }
        }

        if let Some(which) = self.open {
            let x = match which {
                Which::Juego => 4.0,
                Which::Ayuda => 4.0 + 5.0 * GLYPH + 12.0,
            };
            self.draw_dropdown(ui, painter, which, x, win_w, current_difficulty);
        }
    }

    fn dropdown_rect(&self, which: Which, x: f32, win_w: f32) -> Rect {
        let (n_items, sep) = match which {
            Which::Juego => (6usize, true),
            Which::Ayuda => (3, false),
        };
        let w = 18.0 * GLYPH;
        let h = (n_items as f32) * ITEM_H + if sep { 2.0 * 3.0 } else { 0.0 };
        let max = egui::pos2((x - 2.0 + w).min(win_w), MENU_H + h);
        Rect::from_min_max(egui::pos2(x - 2.0, MENU_H), max)
    }

    fn draw_dropdown(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        which: Which,
        x: f32,
        win_w: f32,
        current_difficulty: Difficulty,
    ) {
        let input = ui.ctx().input(|i| i.clone());
        let items: &[&str] = match which {
            Which::Juego => &[
                i18n::MENU_NEW_GAME,
                i18n::MENU_BEGINNER,
                i18n::MENU_INTERMEDIATE,
                i18n::MENU_EXPERT,
                i18n::MENU_CUSTOM,
                i18n::MENU_EXIT,
            ],
            Which::Ayuda => &[
                if self.muted {
                    i18n::MENU_UNMUTE
                } else {
                    i18n::MENU_MUTE
                },
                i18n::HOWTO_TITLE,
                i18n::MENU_ABOUT,
            ],
        };
        let sep_before: Vec<usize> = match which {
            Which::Juego => vec![1, 3, 6],
            Which::Ayuda => vec![1],
        };
        let w = 18.0 * GLYPH;
        let rect = self.dropdown_rect(which, x, win_w);
        painter.rect_filled(rect, 0.0, painter::palette::SILVER);
        let mut y = MENU_H;
        for (i, text) in items.iter().enumerate() {
            if sep_before.contains(&i) {
                // Separador.
                painter.hline(x..=x + w, y + 1.0, Stroke::new(1.0, painter::palette::DARK));
                painter.hline(
                    x..=x + w,
                    y + 2.0,
                    Stroke::new(1.0, painter::palette::LIGHT),
                );
                y += 3.0;
            }
            let r = Rect::from_min_max(egui::pos2(x, y), egui::pos2(x + w, y + ITEM_H));
            let hovered = input.pointer.hover_pos().is_some_and(|p| r.contains(p));
            let is_current = which == Which::Juego
                && matches!(
                    (i, current_difficulty),
                    (1, Difficulty::Beginner)
                        | (2, Difficulty::Intermediate)
                        | (3, Difficulty::Expert)
                );
            if hovered || is_current {
                painter.rect_filled(r, 0.0, Color32::from_rgb(0x00, 0x00, 0x80));
            }
            painter.text(
                egui::pos2(x + 8.0, r.center().y),
                Align2::LEFT_CENTER,
                text,
                painter::pixel_font(),
                if hovered || is_current {
                    painter::palette::LIGHT
                } else {
                    painter::palette::BLACK
                },
            );
            if hovered
                && input.pointer.button_clicked(PointerButton::Primary)
                && input.pointer.interact_pos().is_some_and(|p| r.contains(p))
            {
                let action = match (which, i) {
                    (Which::Juego, 0) => MenuAction::NewGame,
                    (Which::Juego, 1) => MenuAction::Difficulty(Difficulty::Beginner),
                    (Which::Juego, 2) => MenuAction::Difficulty(Difficulty::Intermediate),
                    (Which::Juego, 3) => MenuAction::Difficulty(Difficulty::Expert),
                    (Which::Juego, 4) => MenuAction::OpenCustom,
                    (Which::Juego, 5) => MenuAction::Exit,
                    (Which::Ayuda, 0) => MenuAction::ToggleMute,
                    (Which::Ayuda, 1) => MenuAction::OpenHowTo,
                    (Which::Ayuda, 2) => MenuAction::OpenAbout,
                    _ => unreachable!(),
                };
                self.open = None;
                self.action = Some(action);
                return;
            }
            y += ITEM_H;
        }
        // Marco del desplegable (por encima de los fondos).
        let rect = self.dropdown_rect(which, x, win_w);
        painter.hline(
            rect.min.x..=rect.max.x,
            rect.min.y,
            Stroke::new(1.0, painter::palette::LIGHT),
        );
        painter.hline(
            rect.min.x..=rect.max.x,
            rect.max.y - 1.0,
            Stroke::new(1.0, painter::palette::DARK),
        );
        painter.vline(
            rect.min.x,
            rect.min.y..=rect.max.y,
            Stroke::new(1.0, painter::palette::LIGHT),
        );
        painter.vline(
            rect.max.x - 1.0,
            rect.min.y..=rect.max.y,
            Stroke::new(1.0, painter::palette::DARK),
        );
    }

    /// Dibuja el diálogo activo, centrado en la ventana.
    pub fn draw_dialog(&mut self, ui: &mut egui::Ui, win: Rect) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        let painter0 = menu_painter(ui);
        let painter = &painter0;
        let input = ui.ctx().input(|i| i.clone());

        let (size, title) = match dialog {
            Dialog::Custom(_) => (Vec2::new(232.0, 168.0), i18n::CUSTOM_TITLE),
            Dialog::About => (Vec2::new(192.0, 160.0), i18n::ABOUT_TITLE),
            Dialog::HowTo => (Vec2::new(232.0, 144.0), i18n::HOWTO_TITLE),
            Dialog::NewRecord { .. } => (Vec2::new(208.0, 96.0), i18n::RECORD_TITLE),
        };
        let min = egui::pos2((win.width() - size.x) / 2.0, (win.height() - size.y) / 2.0);
        let dbox = Rect::from_min_max(min, min + size);
        painter::frame_2(painter, dbox, painter::palette::SILVER, false);

        // Barra de título.
        let titlebar = Rect::from_min_max(
            dbox.min + egui::vec2(2.0, 2.0),
            dbox.min + egui::vec2(dbox.width() - 2.0, 18.0),
        );
        painter.rect_filled(titlebar, 0.0, Color32::from_rgb(0x00, 0x00, 0x80));
        painter.text(
            egui::pos2(titlebar.min.x + 4.0, titlebar.center().y),
            Align2::LEFT_CENTER,
            title,
            painter::pixel_font(),
            painter::palette::LIGHT,
        );
        let close = Rect::from_min_max(
            egui::pos2(titlebar.max.x - 14.0, titlebar.center().y - 5.0),
            egui::pos2(titlebar.max.x - 4.0, titlebar.center().y + 5.0),
        );
        painter::bevel_1(painter, close, painter::palette::SILVER, false);
        painter.text(
            close.center(),
            Align2::CENTER_CENTER,
            "x",
            painter::pixel_font(),
            painter::palette::BLACK,
        );
        if input.pointer.button_clicked(PointerButton::Primary)
            && input
                .pointer
                .interact_pos()
                .is_some_and(|p| close.contains(p))
        {
            self.action = Some(MenuAction::DialogDismissed);
            return;
        }

        let mut closed = false;
        match &mut dialog {
            Dialog::Custom(state) => {
                self.custom_content(ui, state, dbox, titlebar);
                closed = matches!(
                    self.action,
                    Some(MenuAction::CustomAccepted(_)) | Some(MenuAction::DialogDismissed)
                );
            }
            Dialog::About => {
                self.text_content(painter, i18n::ABOUT_TEXT, dbox, titlebar);
                if self.dialog_button(painter, &input, dbox, i18n::CUSTOM_OK) {
                    self.action = Some(MenuAction::DialogDismissed);
                    closed = true;
                }
            }
            Dialog::HowTo => {
                self.text_content(painter, i18n::HOWTO_TEXT, dbox, titlebar);
                if self.dialog_button(painter, &input, dbox, i18n::CUSTOM_OK) {
                    self.action = Some(MenuAction::DialogDismissed);
                    closed = true;
                }
            }
            Dialog::NewRecord {
                difficulty,
                seconds,
                prev,
            } => {
                let mut msg = i18n::RECORD_FORMAT
                    .replace("{difficulty}", difficulty)
                    .replace("{seconds}", &seconds.to_string());
                if let Some(prev) = prev {
                    msg.push_str(&format!("\nAnterior: {} s", prev));
                }
                self.text_content(painter, &msg, dbox, titlebar);
                if self.dialog_button(painter, &input, dbox, i18n::CUSTOM_OK) {
                    self.action = Some(MenuAction::DialogDismissed);
                    closed = true;
                }
            }
        }
        if !closed {
            self.dialog = Some(dialog);
        }
    }

    fn custom_content(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut CustomState,
        dbox: Rect,
        titlebar: Rect,
    ) {
        let painter0 = menu_painter(ui);
        let painter = &painter0;
        let input = ui.ctx().input(|i| i.clone());
        let fields = [
            (i18n::CUSTOM_ROWS, 0usize),
            (i18n::CUSTOM_COLS, 1),
            (i18n::CUSTOM_MINES, 2),
        ];
        let mut y = titlebar.max.y + 10.0;
        for (label, idx) in fields {
            let lw = label.len() as f32 * GLYPH;
            painter.text(
                egui::pos2(dbox.min.x + 12.0, y + GLYPH / 2.0),
                Align2::LEFT_CENTER,
                label,
                painter::pixel_font(),
                painter::palette::BLACK,
            );
            let box_r = Rect::from_min_max(
                egui::pos2(dbox.min.x + 12.0 + lw + 8.0, y),
                egui::pos2(dbox.min.x + 12.0 + lw + 8.0 + 72.0, y + 16.0),
            );
            painter::bevel_1(painter, box_r, painter::palette::LIGHT, true);
            let value = match idx {
                0 => &state.rows,
                1 => &state.cols,
                _ => &state.mines,
            };
            painter.text(
                box_r.center(),
                Align2::CENTER_CENTER,
                value,
                painter::pixel_font(),
                painter::palette::BLACK,
            );
            // Focus.
            if input.pointer.button_clicked(PointerButton::Primary)
                && input
                    .pointer
                    .interact_pos()
                    .is_some_and(|p| box_r.contains(p))
            {
                state.focus = Some(idx);
                state.error = false;
            }
            // Edición: solo dígitos y backspace.
            if state.focus == Some(idx) {
                let field = match idx {
                    0 => &mut state.rows,
                    1 => &mut state.cols,
                    _ => &mut state.mines,
                };
                for event in input.events.iter() {
                    match event {
                        egui::Event::Text(t) => {
                            if t.chars().all(|c| c.is_ascii_digit()) && field.len() < 3 {
                                field.insert_str(field.len(), t);
                                state.error = false;
                            }
                        }
                        egui::Event::Key { key, pressed, .. }
                            if *pressed && *key == egui::Key::Backspace =>
                        {
                            field.pop();
                        }
                        _ => {}
                    }
                }
            }
            y += 28.0;
        }

        if state.error {
            let msg = i18n::CUSTOM_INVALID;
            let lines = wrap(msg, ((dbox.width() - 24.0) / GLYPH) as usize);
            for (i, line) in lines.iter().enumerate() {
                painter.text(
                    egui::pos2(dbox.min.x + 12.0, y + 4.0 + i as f32 * (GLYPH + 2.0)),
                    Align2::LEFT_CENTER,
                    line,
                    painter::pixel_font(),
                    painter::palette::RED,
                );
            }
        }

        // Botones.
        let btn_ok = Rect::from_min_max(
            egui::pos2(dbox.min.x + 24.0, dbox.max.y - 26.0),
            egui::pos2(dbox.min.x + 24.0 + 72.0, dbox.max.y - 8.0),
        );
        let btn_cancel = Rect::from_min_max(
            egui::pos2(dbox.min.x + 112.0, dbox.max.y - 26.0),
            egui::pos2(dbox.min.x + 112.0 + 72.0, dbox.max.y - 8.0),
        );
        if self.button(painter, &input, btn_ok, i18n::CUSTOM_OK) {
            let parse = |s: &str| s.parse::<usize>().ok();
            match (parse(&state.rows), parse(&state.cols), parse(&state.mines)) {
                (Some(r), Some(c), Some(m)) if r > 0 && c > 0 && m > 0 && m < r * c => {
                    self.action = Some(MenuAction::CustomAccepted((r, c, m)));
                    self.dialog = None;
                }
                _ => {
                    state.error = true;
                }
            }
        }
        if self.button(painter, &input, btn_cancel, i18n::CUSTOM_CANCEL) {
            self.dialog = None;
            self.action = Some(MenuAction::DialogDismissed);
        }
    }

    fn text_content(&self, painter: &egui::Painter, text: &str, dbox: Rect, titlebar: Rect) {
        let lines = wrap(text, ((dbox.width() - 24.0) / GLYPH) as usize);
        let mut y = titlebar.max.y + 14.0;
        for line in lines {
            painter.text(
                egui::pos2(dbox.min.x + 12.0, y),
                Align2::LEFT_CENTER,
                line,
                painter::pixel_font(),
                painter::palette::BLACK,
            );
            y += GLYPH + 3.0;
        }
    }

    /// Botón clásico; devuelve true si fue pulsado.
    fn button(
        &mut self,
        painter: &egui::Painter,
        input: &egui::InputState,
        rect: Rect,
        label: &str,
    ) -> bool {
        let pressed = input.pointer.button_pressed(PointerButton::Primary)
            && input.pointer.hover_pos().is_some_and(|p| rect.contains(p));
        let hovered = input.pointer.hover_pos().is_some_and(|p| rect.contains(p));
        if hovered {
            painter::bevel_1(painter, rect, painter::palette::SILVER, true);
        } else {
            painter::bevel_1(painter, rect, painter::palette::SILVER, false);
        }
        if !pressed {
            // Fondo base si no está pulsado (el bisel hundido ya lo pinta bevel_1).
            painter.rect_filled(rect.shrink(2.0), 0.0, painter::palette::SILVER);
        }
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            painter::pixel_font(),
            painter::palette::BLACK,
        );
        input.pointer.button_clicked(PointerButton::Primary)
            && input
                .pointer
                .interact_pos()
                .is_some_and(|p| rect.contains(p))
    }

    /// Botón único al pie (diálogos de texto).
    fn dialog_button(
        &mut self,
        painter: &egui::Painter,
        input: &egui::InputState,
        dbox: Rect,
        label: &str,
    ) -> bool {
        let rect = Rect::from_min_max(
            egui::pos2((dbox.min.x + dbox.max.x) / 2.0 - 36.0, dbox.max.y - 28.0),
            egui::pos2((dbox.min.x + dbox.max.x) / 2.0 + 36.0, dbox.max.y - 10.0),
        );
        self.button(painter, input, rect, label)
    }
}

/// Rodea un texto a un máximo de `max_chars` caracteres por línea.
fn wrap(text: &str, max_chars: usize) -> Vec<String> {
    if max_chars < 4 {
        return text.lines().map(|l| l.to_owned()).collect();
    }
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split(' ') {
            if line.is_empty() {
                line = word.to_owned();
            } else if (line.len() + 1 + word.len()) <= max_chars {
                line.push(' ');
                line.push_str(word);
            } else {
                lines.push(std::mem::take(&mut line));
                line = word.to_owned();
            }
        }
        lines.push(line);
    }
    lines
}
