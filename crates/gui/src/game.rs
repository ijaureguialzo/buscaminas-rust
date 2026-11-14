//! Vista de juego: dibuja la piel 95, traduce la entrada a eventos del motor
//! y mantiene el temporizador.

use std::time::{Duration, Instant};

use buscaminas_core::{Difficulty, Game, GameEvent, GameState, Outcome};
use eframe::egui;

use crate::audio::{Audio, AudioSound};
use crate::painter;
use crate::painter::SmileyState;
use crate::records::Records;
use crate::ui::{MENU_H, Menu};

const WIN_MARGIN: f32 = 2.0;
const FRAME: f32 = 2.0;
const INNER_PAD: f32 = 3.0;
const HEADER_H: f32 = 34.0;
const HEADER_GAP: f32 = 5.0;
const BOARD_PAD: f32 = 2.0;

/// Tamaño interno de la ventana (unidades 1x) para un tablero dado.
pub fn inner_size(rows: usize, cols: usize) -> egui::Vec2 {
    let content = 2.0 * (WIN_MARGIN + FRAME + INNER_PAD);
    egui::vec2(
        content + cols as f32 * painter::CELL,
        MENU_H
            + 2.0 * (WIN_MARGIN + FRAME + INNER_PAD)
            + HEADER_H
            + HEADER_GAP
            + BOARD_PAD
            + rows as f32 * painter::CELL,
    )
}

/// Vista del juego.
pub struct GameView {
    difficulty: Difficulty,
    game: Game,
    last_tick: Instant,
}

impl GameView {
    pub fn new(difficulty: Difficulty) -> Self {
        Self {
            difficulty,
            game: Game::new(difficulty, Self::fresh_seed()),
            last_tick: Instant::now(),
        }
    }

    pub fn new_game(&mut self, difficulty: Difficulty) {
        self.difficulty = difficulty;
        self.game = Game::new(difficulty, Self::fresh_seed());
        self.last_tick = Instant::now();
    }

    fn fresh_seed() -> u64 {
        rand::RngExt::random(&mut rand::rng())
    }

    /// Partida auto-jugada (verificación visual de fin de partida).
    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub fn demo(difficulty: Difficulty, mode: &str) -> Self {
        let mut view = Self::new(difficulty);
        // Primer click: coloca las minas (siempre seguro).
        view.game.apply(GameEvent::Reveal { row: 0, col: 0 });
        let (rows, cols) = (view.game.rows(), view.game.cols());
        let mines: std::collections::HashSet<usize> =
            view.game.mine_indices().into_iter().collect();
        match mode {
            "lose" => {
                if let Some(i) = view.game.mine_indices().into_iter().next() {
                    view.game.apply(GameEvent::Reveal {
                        row: i / cols,
                        col: i % cols,
                    });
                }
            }
            "win" => {
                for i in 0..rows * cols {
                    if mines.contains(&i) {
                        view.game.apply(GameEvent::Flag {
                            row: i / cols,
                            col: i % cols,
                        });
                    }
                }
                for i in 0..rows * cols {
                    if !mines.contains(&i) && view.game.state() != GameState::Won {
                        view.game.apply(GameEvent::Reveal {
                            row: i / cols,
                            col: i % cols,
                        });
                    }
                }
            }
            _ => {}
        }
        view.last_tick = Instant::now();
        view
    }

    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    /// Dibuja la interfaz completa y procesa la entrada.
    pub fn layout(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        audio: &mut Audio,
        records: &mut Records,
        menu: &mut Menu,
    ) {
        let win = ui.max_rect();
        let (rows, cols) = (self.game.rows(), self.game.cols());

        // Redimensionar la ventana si la dificultad cambió.
        let want = inner_size(rows, cols);
        let got = win.size();
        if (got.x - want.x).abs() > 1.0 || (got.y - want.y).abs() > 1.0 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(want));
        }

        let painter = ui.painter();

        // Marco exterior (bisel saliente) que contiene cabecera y tablero.
        let frame_box = egui::Rect::from_min_max(
            egui::pos2(WIN_MARGIN, MENU_H + WIN_MARGIN),
            egui::pos2(win.max.x - WIN_MARGIN, win.max.y - WIN_MARGIN),
        );
        painter::frame_2(painter, frame_box, painter::palette::SILVER, false);

        // Cabecera: LED (contador) + smiley + LED (timer).
        let header = egui::Rect::from_min_max(
            egui::pos2(
                WIN_MARGIN + FRAME + INNER_PAD,
                MENU_H + WIN_MARGIN + FRAME + INNER_PAD,
            ),
            egui::pos2(
                WIN_MARGIN + FRAME + INNER_PAD + cols as f32 * painter::CELL,
                MENU_H + WIN_MARGIN + FRAME + INNER_PAD + HEADER_H,
            ),
        );
        let led_size = egui::vec2(36.0, 20.0);
        let led_left = egui::Rect::from_min_max(
            header.min + egui::vec2(3.0, (HEADER_H - led_size.y) / 2.0),
            header.min + egui::vec2(3.0, (HEADER_H - led_size.y) / 2.0) + led_size,
        );
        let led_right = egui::Rect::from_min_max(
            header.max - egui::vec2(3.0 + led_size.x, led_size.y + (HEADER_H - led_size.y) / 2.0),
            header.max - egui::vec2(3.0, (HEADER_H - led_size.y) / 2.0),
        );
        let smiley_rect = egui::Rect::from_center_size(
            egui::pos2(header.center().x, header.center().y),
            egui::vec2(28.0, 28.0),
        );

        let input = ctx.input(|i| i.clone());
        let pressed_board = input.pointer.button_pressed(egui::PointerButton::Primary)
            && input
                .pointer
                .hover_pos()
                .is_some_and(|p| board_rect(rows, cols).contains(p));

        // Dibujo (lecturas de solo del motor).
        let smiley_state = {
            let g = self.game();
            let state = g.state();
            painter::led(painter, led_left, g.mines_remaining());
            painter::led(painter, led_right, g.time_display() as i32);
            painter::smiley(
                painter,
                smiley_rect,
                match state {
                    GameState::Lost => SmileyState::Dead,
                    GameState::Won => SmileyState::Cool,
                    _ => {
                        if pressed_board {
                            SmileyState::Pressed
                        } else {
                            SmileyState::Neutral
                        }
                    }
                },
            );

            let board = board_rect(rows, cols);
            painter::frame_2(painter, board, painter::palette::SILVER, true);
            for r in 0..rows {
                for c in 0..cols {
                    if let Some(ds) = g.display(r, c) {
                        painter::cell(painter, cell_rect(r, c, board), ds);
                    }
                }
            }
            state
        };

        // Entrada (cambios sobre el motor).
        if menu.dialog_open() {
            return;
        }
        let clicked = input.pointer.button_clicked(egui::PointerButton::Primary);
        let right_clicked = input.pointer.button_clicked(egui::PointerButton::Secondary);
        let pos = input.pointer.interact_pos();

        if let Some(p) = pos {
            if smiley_rect.contains(p) && clicked {
                self.new_game(self.difficulty);
                return;
            }
            let board = board_rect(rows, cols);
            if board.shrink(BOARD_PAD - 1.0).contains(p) {
                let (r, c) = cell_from_pos(p, board);
                let event = if right_clicked {
                    GameEvent::Flag { row: r, col: c }
                } else if clicked {
                    GameEvent::Reveal { row: r, col: c }
                } else {
                    return;
                };
                let outcome = self.game.apply(event);
                self.after_outcome(outcome, audio, records, menu);
            }
        }
        let _ = smiley_state;
    }

    fn after_outcome(
        &self,
        outcome: Outcome,
        audio: &mut Audio,
        records: &mut Records,
        menu: &mut Menu,
    ) {
        match outcome {
            Outcome::Reveal => audio.play(AudioSound::Click),
            Outcome::FlagAdded | Outcome::FlagRemoved => audio.play(AudioSound::Flag),
            Outcome::Lost => audio.play(AudioSound::Boom),
            Outcome::Won => {
                audio.play(AudioSound::Fanfare);
                let key = self.difficulty.key();
                let prev = records.best(&key);
                records.note_win(&key, self.game.time());
                if let Some((k, t)) = records.take_new_record() {
                    menu.open_new_record(k, t, prev);
                }
            }
            Outcome::None => {}
        }
    }

    /// Tick del temporizador (una vez por segundo, también con la ventana oculta).
    pub fn tick(&mut self, ctx: &egui::Context) {
        if !self.game.timer_running() {
            return;
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick);
        self.last_tick = now;
        for _ in 0..dt.as_secs() {
            self.game.apply(GameEvent::Tick);
        }
        if self.game.timer_running() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }
}

/// Rect del tablero (con su marco hundido de 2 px).
fn board_rect(rows: usize, cols: usize) -> egui::Rect {
    let x = WIN_MARGIN + FRAME + INNER_PAD;
    let y = MENU_H + WIN_MARGIN + FRAME + INNER_PAD + HEADER_H + HEADER_GAP;
    egui::Rect::from_min_max(
        egui::pos2(x, y),
        egui::pos2(
            x + cols as f32 * painter::CELL,
            y + rows as f32 * painter::CELL + 2.0 * BOARD_PAD,
        ),
    )
}

/// Rect de una celda dentro del tablero.
fn cell_rect(row: usize, col: usize, board: egui::Rect) -> egui::Rect {
    let x = board.min.x + BOARD_PAD + col as f32 * painter::CELL;
    let y = board.min.y + BOARD_PAD + row as f32 * painter::CELL;
    egui::Rect::from_min_max(
        egui::pos2(x, y),
        egui::pos2(x + painter::CELL, y + painter::CELL),
    )
}

fn cell_from_pos(p: egui::Pos2, board: egui::Rect) -> (usize, usize) {
    let x = p.x - board.min.x - BOARD_PAD;
    let y = p.y - board.min.y - BOARD_PAD;
    let c = (x / painter::CELL).floor() as i64;
    let r = (y / painter::CELL).floor() as i64;
    (r.clamp(0, 1024) as usize, c.clamp(0, 1024) as usize)
}
