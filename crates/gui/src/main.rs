//! Buscaminas (gui) — punto de entrada.

mod audio;
mod game;
mod i18n;
mod icon;
mod painter;
mod records;
mod ui;

use buscaminas_core::{Custom, Difficulty};
use eframe::egui;

/// Aplicación.
struct App {
    game: game::GameView,
    audio: audio::Audio,
    records: records::Records,
    menu: ui::Menu,
    last_native_scale: f32,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        // Escalado HiDPI con números enteros (1x/2x/3x) siguiendo la densidad
        // del monitor.
        let native = ctx.input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0));
        if (native - self.last_native_scale).abs() > 0.25 {
            self.last_native_scale = native;
            ctx.set_pixels_per_point(native.round().clamp(1.0, 3.0));
        }

        // Tick del temporizador (avanza aunque la ventana esté oculta).
        self.game.tick(&ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(painter::palette::SILVER))
            .show(ui, |ui| {
                self.game
                    .layout(&ctx, ui, &mut self.audio, &mut self.records, &mut self.menu);
            });

        // Menú en la UI raíz (por encima del tablero): el panel reordena las
        // formas y el desplegable quedaría bajo el smiley.
        self.menu
            .install(ui, ui.max_rect().width(), self.game.difficulty());

        // Diálogos por encima de todo.
        self.menu.draw_dialog(ui, ui.max_rect());

        // Acciones pendientes del menú.
        while let Some(action) = self.menu.take_action() {
            self.handle_action(action, &ctx);
        }

        // Atajo N = nueva partida.
        if !self.menu.dialog_open() && ctx.input(|i| i.key_pressed(egui::Key::N)) {
            self.game.new_game(self.game.difficulty());
        }

        // Cierre solicitado desde el menú.
        if ctx.input(|i| i.viewport().close_requested()) {
            self.records.save();
        }
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let native = cc
            .egui_ctx
            .input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0));
        let scale = native.round().clamp(1.0, 3.0);
        cc.egui_ctx.set_pixels_per_point(scale);
        install_fonts_and_style(&cc.egui_ctx);

        let mut menu = ui::Menu::new();
        let game = match demo_mode() {
            Some(m) => game::GameView::demo(Difficulty::Beginner, m.as_str()),
            None => game::GameView::new(start_difficulty()),
        };
        let audio = audio::Audio::new();
        menu.set_muted(audio.muted());
        App {
            game,
            audio,
            records: records::Records::load(),
            menu,
            last_native_scale: scale,
        }
    }

    fn handle_action(&mut self, action: ui::MenuAction, ctx: &egui::Context) {
        match action {
            ui::MenuAction::NewGame => self.game.new_game(self.game.difficulty()),
            ui::MenuAction::Difficulty(d) => self.game.new_game(d),
            ui::MenuAction::OpenCustom => self.menu.open_custom(),
            ui::MenuAction::ToggleMute => {
                self.audio.toggle_mute();
                self.menu.set_muted(self.audio.muted());
            }
            ui::MenuAction::OpenAbout => self.menu.open_about(),
            ui::MenuAction::OpenHowTo => self.menu.open_howto(),
            ui::MenuAction::Exit => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            ui::MenuAction::CustomAccepted((rows, cols, mines)) => {
                if let Ok(c) = Custom::new(rows, cols, mines) {
                    self.game.new_game(Difficulty::Custom(c));
                }
            }
            ui::MenuAction::DialogDismissed => {}
        }
    }
}

/// Fuente pixel y estilo plano para la piel 95.
fn install_fonts_and_style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "pixel".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/PressStart2P-Regular.ttf"
        ))),
    );
    let name = "pixel".to_owned();
    fonts
        .families
        .insert(egui::FontFamily::Proportional, vec![name.clone()]);
    fonts
        .families
        .insert(egui::FontFamily::Monospace, vec![name]);
    ctx.set_fonts(fonts);

    let font_id = egui::FontId {
        family: egui::FontFamily::Name("pixel".into()),
        size: 8.0,
    };
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        ctx.style_mut_of(theme, |style| {
            style.visuals = egui::Visuals::light();
            for f in style.text_styles.values_mut() {
                *f = font_id.clone();
            }
            style.spacing.item_spacing = egui::vec2(0.0, 0.0);
            style.spacing.button_padding = egui::vec2(0.0, 0.0);
            style.animation_time = 0.0;
        });
    }
}

/// `--demo win|lose`: partida auto-jugada (verificación visual).
fn demo_mode() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.windows(2)
        .find(|w| w[0] == "--demo")
        .map(|w| w[1].clone())
}

/// Dificultad inicial opcional (`--difficulty novato|intermedio|experto`),
/// para pruebas automatizadas; por defecto es Novato.
fn start_difficulty() -> Difficulty {
    let args: Vec<String> = std::env::args().collect();
    args.windows(2)
        .find(|w| w[0] == "--difficulty")
        .and_then(|w| match w[1].as_str() {
            "novato" => Some(Difficulty::Beginner),
            "intermedio" => Some(Difficulty::Intermediate),
            "experto" => Some(Difficulty::Expert),
            _ => None,
        })
        .unwrap_or(Difficulty::Beginner)
}

fn main() -> eframe::Result {
    let builder = egui::ViewportBuilder::default()
        .with_title(i18n::APP_NAME)
        .with_resizable(false);
    let builder = icon::apply(builder);

    let options = eframe::NativeOptions {
        viewport: builder,
        ..Default::default()
    };

    eframe::run_native(
        i18n::APP_NAME,
        options,
        Box::new(|_cc| Ok(Box::new(App::new(_cc)))),
    )
}
