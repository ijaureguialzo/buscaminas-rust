use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;

use crate::cell::Cell;
use crate::difficulty::Difficulty;
use crate::timer::Timer;

/// Estado global de la partida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    /// A la espera del primer click: sin minas colocadas.
    Waiting,
    /// En curso.
    Playing,
    /// Derrota.
    Lost,
    /// Victoria.
    Won,
}

/// Evento que el jugador (o el sistema) envía al motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    /// Abre la celda (o ejecuta el chording si está revelada).
    Reveal { row: usize, col: usize },
    /// Alterna la bandera de la celda.
    Flag { row: usize, col: usize },
    /// Un segundo ha transcurrido.
    Tick,
}

/// Qué ha provocado un evento, para que la interfaz reaccione (p. ej. sonido).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// La acción no ha cambiado nada.
    None,
    /// Se ha revelado al menos una celda.
    Reveal,
    /// Se ha colocado una bandera.
    FlagAdded,
    /// Se ha retirado una bandera.
    FlagRemoved,
    /// La partida ha terminado en derrota.
    Lost,
    /// La partida ha terminado en victoria.
    Won,
}

/// Cómo debe representarse una celda (decidido por el contexto de la partida).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayState {
    /// Oculta, sin bandera: bisel saliente.
    Hidden,
    /// Con bandera: se dibuja la minera.
    Flagged,
    /// Revelada y vacía (0 minas vecinas).
    Zero,
    /// Revelada con ese número de minas vecinas (1-8).
    Number(u8),
    /// Mina revelada.
    Mine,
    /// La mina que el jugador ha abierto: fondo rojo.
    Exploded,
    /// Bandera colocada en una celda sin mina, tras la derrota: mina con X.
    WrongFlag,
}

/// La partida.
pub struct Game {
    difficulty: Difficulty,
    rows: usize,
    cols: usize,
    cells: Vec<Cell>,
    state: GameState,
    rng: StdRng,
    timer: Timer,
    /// Mina que el jugador ha abierto (si la partida ha terminado en derrota).
    exploded: Option<usize>,
}

impl Game {
    /// Crea una partida nueva en el estado `Waiting` (sin minas colocadas).
    ///
    /// La semilla controla la generación de minas: misma semilla, misma dificultad
    /// y mismo primer click producen el mismo tablero.
    pub fn new(difficulty: Difficulty, seed: u64) -> Self {
        let rows = difficulty.rows();
        let cols = difficulty.cols();
        Self {
            difficulty,
            rows,
            cols,
            cells: vec![Cell::default(); rows * cols],
            state: GameState::Waiting,
            rng: StdRng::seed_from_u64(seed),
            timer: Timer::new(),
            exploded: None,
        }
    }

    /// Reinicia la partida con la misma dificultad y una semilla nueva.
    pub fn reset(&mut self, seed: u64) {
        let difficulty = self.difficulty;
        *self = Self::new(difficulty, seed);
    }

    // ------------------------------------------------------------- consultas

    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }

    pub fn state(&self) -> GameState {
        self.state
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn cells(&self) -> usize {
        self.rows * self.cols
    }

    pub fn mines_total(&self) -> usize {
        self.difficulty.mines()
    }

    /// Banderas colocadas actualmente.
    pub fn flag_count(&self) -> usize {
        self.cells.iter().filter(|c| c.flagged).count()
    }

    /// Minas restantes: `minas − banderas` (admite negativos).
    pub fn mines_remaining(&self) -> i32 {
        self.mines_total() as i32 - self.flag_count() as i32
    }

    /// Segundos transcurridos (sin tope).
    pub fn time(&self) -> u32 {
        self.timer.elapsed()
    }

    /// Segundos para mostrar, topados en 999.
    pub fn time_display(&self) -> u32 {
        self.timer.display()
    }

    /// La mina que el jugador ha abierto, si la partida ha terminado en derrota.
    pub fn exploded_cell(&self) -> Option<(usize, usize)> {
        self.exploded.map(|i| (i / self.cols, i % self.cols))
    }

    /// Celda por índice plano, si existe.
    pub fn cell(&self, i: usize) -> Option<&Cell> {
        self.cells.get(i)
    }

    /// El temporizador está corriendo (partida en curso).
    pub fn timer_running(&self) -> bool {
        self.timer.is_running()
    }

    pub fn is_mine(&self, row: usize, col: usize) -> bool {
        self.cells_at(row, col).is_some_and(|c| c.mine)
    }

    pub fn is_revealed(&self, row: usize, col: usize) -> bool {
        self.cells_at(row, col).is_some_and(|c| c.revealed)
    }

    pub fn is_flagged(&self, row: usize, col: usize) -> bool {
        self.cells_at(row, col).is_some_and(|c| c.flagged)
    }

    /// Estado de representación de una celda (para la piel).
    pub fn display(&self, row: usize, col: usize) -> Option<DisplayState> {
        let i = self.index(row, col)?;
        let c = &self.cells[i];
        let ds = if c.revealed {
            if c.mine {
                if self.state == GameState::Lost && Some(i) == self.exploded {
                    DisplayState::Exploded
                } else {
                    DisplayState::Mine
                }
            } else if c.neighbors == 0 {
                DisplayState::Zero
            } else {
                DisplayState::Number(c.neighbors)
            }
        } else if c.flagged {
            if self.state == GameState::Lost && !c.mine {
                DisplayState::WrongFlag
            } else {
                DisplayState::Flagged
            }
        } else {
            DisplayState::Hidden
        };
        Some(ds)
    }

    /// Índices de las minas colocadas (para tests y depuración).
    pub fn mine_indices(&self) -> Vec<usize> {
        (0..self.cells.len())
            .filter(|&i| self.cells[i].mine)
            .collect()
    }

    /// Índice plano de una celda, si está dentro del tablero.
    pub fn index(&self, row: usize, col: usize) -> Option<usize> {
        if row < self.rows && col < self.cols {
            Some(row * self.cols + col)
        } else {
            None
        }
    }

    fn cells_at(&self, row: usize, col: usize) -> Option<&Cell> {
        self.index(row, col).map(|i| &self.cells[i])
    }

    /// Índices de las celdas vecinas (hasta 8) de un índice plano.
    pub fn neighbor_indices(&self, i: usize) -> Vec<usize> {
        let r = i as isize / self.cols as isize;
        let c = i as isize % self.cols as isize;
        let mut out = Vec::with_capacity(8);
        for dr in -1isize..=1 {
            for dc in -1isize..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r + dr;
                let nc = c + dc;
                if (0..self.rows as isize).contains(&nr) && (0..self.cols as isize).contains(&nc) {
                    out.push((nr as usize) * self.cols + nc as usize);
                }
            }
        }
        out
    }

    fn is_neighbor(&self, a: usize, b: usize) -> bool {
        self.neighbor_indices(a).contains(&b)
    }

    // -------------------------------------------------------------- acciones

    /// Aplica un evento a la partida y describe el resultado.
    pub fn apply(&mut self, event: GameEvent) -> Outcome {
        match event {
            GameEvent::Tick => {
                self.timer.tick();
                Outcome::None
            }
            GameEvent::Reveal { row, col } => self.do_reveal(row, col),
            GameEvent::Flag { row, col } => self.do_flag(row, col),
        }
    }

    /// Abre una celda oculta; si es 0, inunda la región conectada.
    /// Un click sobre un número revelado se interpreta como chording.
    fn do_reveal(&mut self, row: usize, col: usize) -> Outcome {
        if matches!(self.state, GameState::Lost | GameState::Won) {
            return Outcome::None;
        }
        let idx = match self.index(row, col) {
            Some(i) => i,
            None => return Outcome::None,
        };
        if self.cells[idx].revealed {
            // Regla Win10: el click simple sobre un número revelado es el chord.
            return self.chord(idx);
        }
        if self.cells[idx].flagged {
            return Outcome::None;
        }

        if self.state == GameState::Waiting {
            self.place_mines(idx);
            self.timer.start();
            self.state = GameState::Playing;
        }

        if self.cells[idx].mine {
            self.lose(idx);
            return Outcome::Lost;
        }

        self.flood(idx);
        self.check_win();
        if self.state == GameState::Won {
            Outcome::Won
        } else {
            Outcome::Reveal
        }
    }

    /// Alterna la bandera de una celda oculta.
    fn do_flag(&mut self, row: usize, col: usize) -> Outcome {
        if matches!(self.state, GameState::Lost | GameState::Won) {
            return Outcome::None;
        }
        let idx = match self.index(row, col) {
            Some(i) => i,
            None => return Outcome::None,
        };
        if self.cells[idx].revealed {
            return Outcome::None;
        }
        self.cells[idx].flagged = !self.cells[idx].flagged;
        if self.cells[idx].flagged {
            Outcome::FlagAdded
        } else {
            Outcome::FlagRemoved
        }
    }

    /// Chording: un click sobre un número revelado cuyo número de banderas vecinas
    /// coincide con él revela todas las vecinas sin bandera.
    fn chord(&mut self, idx: usize) -> Outcome {
        if self.state != GameState::Playing {
            return Outcome::None;
        }
        let cell = self.cells[idx];
        if !cell.revealed || cell.mine || cell.neighbors == 0 {
            return Outcome::None;
        }
        let neighbors = self.neighbor_indices(idx);
        let flags = neighbors.iter().filter(|&&n| self.cells[n].flagged).count() as u8;
        if flags != cell.neighbors {
            return Outcome::None;
        }

        let mut any = false;
        for &n in &neighbors {
            if self.cells[n].flagged || self.cells[n].revealed {
                continue;
            }
            any = true;
            self.cells[n].revealed = true;
            if !self.cells[n].mine {
                self.flood_from(n);
            }
        }
        if !any {
            return Outcome::None;
        }

        let boom = neighbors
            .iter()
            .copied()
            .find(|&n| self.cells[n].mine && self.cells[n].revealed);
        if let Some(b) = boom {
            self.lose(b);
            Outcome::Lost
        } else {
            self.check_win();
            if self.state == GameState::Won {
                Outcome::Won
            } else {
                Outcome::Reveal
            }
        }
    }

    /// Coloca las minas tras el primer click: la celda y sus 8 vecinas quedan
    /// libres, salvo si `minas >= celdas - 8`, en cuyo caso solo la celda.
    fn place_mines(&mut self, first: usize) {
        let cells = self.cells.len();
        let mines = self.mines_total().min(cells);
        let exclude_full_zone = mines + 9 <= cells;
        let mut candidates: Vec<usize> = (0..cells)
            .filter(|&i| {
                if exclude_full_zone {
                    i != first && !self.is_neighbor(i, first)
                } else {
                    i != first
                }
            })
            .collect();
        candidates.shuffle(&mut self.rng);
        for &i in candidates.iter().take(mines) {
            self.cells[i].mine = true;
        }
        for i in 0..cells {
            let count = self
                .neighbor_indices(i)
                .iter()
                .filter(|&&n| self.cells[n].mine)
                .count() as u8;
            self.cells[i].neighbors = count;
        }
    }

    /// Inundación desde `start` (que ya está revelado): expande por los ceros.
    fn flood(&mut self, start: usize) {
        self.cells[start].revealed = true;
        self.flood_from(start);
    }

    fn flood_from(&mut self, start: usize) {
        let mut stack = vec![start];
        while let Some(i) = stack.pop() {
            if self.cells[i].neighbors != 0 || !self.cells[i].revealed {
                continue;
            }
            for n in self.neighbor_indices(i) {
                if !self.cells[n].revealed {
                    self.cells[n].revealed = true;
                    if self.cells[n].neighbors == 0 {
                        stack.push(n);
                    }
                }
            }
        }
    }

    /// La partida termina en derrota: la mina `boom` explotó.
    fn lose(&mut self, boom: usize) {
        self.state = GameState::Lost;
        self.exploded = Some(boom);
        self.timer.stop();
        for c in &mut self.cells {
            if c.mine {
                c.revealed = true;
            }
        }
    }

    /// Si todas las celdas sin mina están reveladas, la partida termina en victoria.
    fn check_win(&mut self) {
        if self.state != GameState::Playing {
            return;
        }
        let hidden_safe = self.cells.iter().filter(|c| !c.mine && !c.revealed).count();
        if hidden_safe == 0 {
            self.state = GameState::Won;
            self.timer.stop();
            for c in &mut self.cells {
                if c.mine {
                    c.flagged = true;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beginner(seed: u64) -> Game {
        Game::new(Difficulty::Beginner, seed)
    }

    /// Busca una celda con las propiedades dadas y la devuelve.
    fn find_cell(g: &Game, f: impl Fn(&Cell) -> bool) -> (usize, usize) {
        for r in 0..g.rows() {
            for c in 0..g.cols() {
                let i = g.index(r, c).unwrap();
                if f(&g.cells[i]) {
                    return (r, c);
                }
            }
        }
        panic!("celda no encontrada");
    }

    // ------------------------------------------------------ construcción

    #[test]
    fn nueva_partida_emieza_en_waiting() {
        let g = beginner(42);
        assert_eq!(g.state(), GameState::Waiting);
        assert_eq!(g.mine_indices(), Vec::new());
        assert_eq!(g.time(), 0);
        assert_eq!(g.mines_remaining(), 10);
    }

    #[test]
    fn reset_reinicia_todo() {
        let mut g = beginner(1);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        g.apply(GameEvent::Flag { row: 1, col: 1 });
        for _ in 0..5 {
            g.apply(GameEvent::Tick);
        }
        g.reset(99);
        assert_eq!(g.state(), GameState::Waiting);
        assert_eq!(g.mine_indices(), Vec::new());
        assert_eq!(g.flag_count(), 0);
        assert_eq!(g.time(), 0);
        assert_eq!(g.mines_remaining(), 10);
    }

    // ------------------------------------------------------ minas

    #[test]
    fn el_primer_click_siempre_es_seguro() {
        for seed in 0..200u64 {
            let mut g = beginner(seed);
            let outcome = g.apply(GameEvent::Reveal { row: 0, col: 0 });
            assert_ne!(outcome, Outcome::Lost, "seed {seed}");
            assert_eq!(g.state(), GameState::Playing);
        }
    }

    #[test]
    fn el_primer_click_siempre_abre_inundacion() {
        // Con las reglas modernas, la vecindad del primer click queda vacía,
        // por lo que el primer click es un 0 y siempre inunda.
        for seed in 0..100u64 {
            let mut g = beginner(seed);
            g.apply(GameEvent::Reveal { row: 4, col: 4 });
            let revealed = (0..g.cells()).filter(|&i| g.cells[i].revealed).count();
            assert!(revealed > 1, "seed {seed}: solo {revealed} celdas");
        }
    }

    #[test]
    fn la_vecindad_del_primer_click_queda_libre() {
        for seed in 0..50u64 {
            let mut g = beginner(seed);
            g.apply(GameEvent::Reveal { row: 4, col: 4 });
            let mines = g.mine_indices();
            assert_eq!(mines.len(), 10);
            for m in mines {
                let i = g.index(4, 4).unwrap();
                assert!(
                    !g.is_neighbor(m, i),
                    "seed {seed}: mina {m} en la vecindad del primer click"
                );
            }
        }
    }

    #[test]
    fn tablero_denso_solo_garantiza_la_celda() {
        // 4x4 con 15 minas: 15 >= 16-8 → solo la celda clicada queda libre.
        let diff = Difficulty::Custom(crate::difficulty::Custom::new(4, 4, 15).unwrap());
        for seed in 0..100u64 {
            let mut g = Game::new(diff, seed);
            let outcome = g.apply(GameEvent::Reveal { row: 0, col: 0 });
            assert_ne!(outcome, Outcome::Lost, "seed {seed}");
            assert_eq!(g.mine_indices().len(), 15);
        }
    }

    #[test]
    fn misma_seena_mismo_tablero() {
        let g1 = {
            let mut g = beginner(7);
            g.apply(GameEvent::Reveal { row: 1, col: 1 });
            g.mine_indices()
        };
        let g2 = {
            let mut g = beginner(7);
            g.apply(GameEvent::Reveal { row: 1, col: 1 });
            g.mine_indices()
        };
        assert_eq!(g1, g2);
    }

    #[test]
    fn distinta_seena_distinto_tablero() {
        let g1 = {
            let mut g = beginner(7);
            g.apply(GameEvent::Reveal { row: 1, col: 1 });
            g.mine_indices()
        };
        let g2 = {
            let mut g = beginner(8);
            g.apply(GameEvent::Reveal { row: 1, col: 1 });
            g.mine_indices()
        };
        assert_ne!(g1, g2);
    }

    // ------------------------------------------------------ apertura

    #[test]
    fn abrir_un_cero_inunda_la_region() {
        // Busca una partida donde el primer click abra una región grande,
        // y verifica que la inundación revela exactamente la región conectada.
        for seed in 0..50u64 {
            let mut g = beginner(seed);
            let outcome = g.apply(GameEvent::Reveal { row: 2, col: 2 });
            if outcome != Outcome::Reveal {
                continue;
            }
            let expected: Vec<bool> = {
                let mut seen = vec![false; g.cells()];
                let mut stack = vec![g.index(2, 2).unwrap()];
                seen[stack[0]] = true;
                while let Some(i) = stack.pop() {
                    if g.cells[i].neighbors == 0 {
                        for n in g.neighbor_indices(i) {
                            if !seen[n] {
                                seen[n] = true;
                                if g.cells[n].neighbors == 0 {
                                    stack.push(n);
                                }
                            }
                        }
                    }
                }
                seen
            };
            for (i, (cell, &exp)) in g.cells.iter().zip(expected.iter()).enumerate() {
                assert_eq!(cell.revealed, exp, "seed {seed}, celda {i}");
            }
        }
    }

    #[test]
    fn abrir_una_mina_derrota() {
        let mut g = beginner(3);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        // Hay minas fuera de la vecindad del primer click: búscalas.
        let mine = g.mine_indices()[0];
        let (r, c) = (mine / g.cols(), mine % g.cols());
        let outcome = g.apply(GameEvent::Reveal { row: r, col: c });
        assert_eq!(outcome, Outcome::Lost);
        assert_eq!(g.state(), GameState::Lost);
        assert_eq!(g.exploded_cell(), Some((r, c)));
    }

    #[test]
    fn en_derrota_se_revelan_todas_las_minas() {
        let mut g = beginner(3);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        let mine = g.mine_indices()[0];
        g.apply(GameEvent::Reveal {
            row: mine / g.cols(),
            col: mine % g.cols(),
        });
        assert!(g.mine_indices().iter().all(|&i| g.cells[i].revealed));
    }

    // ------------------------------------------------------ banderas

    #[test]
    fn bandera_alternante() {
        let mut g = beginner(1);
        assert_eq!(
            g.apply(GameEvent::Flag { row: 0, col: 0 }),
            Outcome::FlagAdded
        );
        assert_eq!(
            g.apply(GameEvent::Flag { row: 0, col: 0 }),
            Outcome::FlagRemoved
        );
        assert!(!g.is_flagged(0, 0));
    }

    #[test]
    fn celda_bandeadada_no_se_abre() {
        let mut g = beginner(1);
        g.apply(GameEvent::Flag { row: 0, col: 0 });
        assert_eq!(g.apply(GameEvent::Reveal { row: 0, col: 0 }), Outcome::None);
        assert!(!g.is_revealed(0, 0));
    }

    #[test]
    fn no_se_bandea_celda_revelada() {
        let mut g = beginner(5);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        // La celda 0,0 quedó revelada (el primer click siempre lo es).
        assert_eq!(g.apply(GameEvent::Flag { row: 0, col: 0 }), Outcome::None);
    }

    // ------------------------------------------------------ chording

    /// Configura una celda revelada con número 1 y su vecina-mina bandeadada,
    /// y verifica que el chord abre el resto.
    #[test]
    fn chord_abre_vecinas_sin_bandera() {
        // Busca (por fuerza bruta) un número revelado con exactamente una
        // vecina-mina y al menos una vecina segura, bandea la mina y el chord
        // debe abrir la segura.
        'outer: for seed in 0..500u64 {
            let mut g = beginner(seed);
            g.apply(GameEvent::Reveal { row: 2, col: 2 });
            for i in 0..g.cells() {
                let c = &g.cells[i];
                if !c.revealed || c.mine || c.neighbors == 0 {
                    continue;
                }
                let hidden: Vec<usize> = g
                    .neighbor_indices(i)
                    .iter()
                    .copied()
                    .filter(|&n| !g.cells[n].revealed)
                    .collect();
                let mines: Vec<usize> = hidden
                    .iter()
                    .copied()
                    .filter(|&n| g.cells[n].mine)
                    .collect();
                let safe: Vec<usize> = hidden
                    .iter()
                    .copied()
                    .filter(|&n| !g.cells[n].mine)
                    .collect();
                if mines.len() != 1 || safe.is_empty() {
                    continue;
                }
                g.apply(GameEvent::Flag {
                    row: mines[0] / g.cols(),
                    col: mines[0] % g.cols(),
                });
                let before = g.cells.iter().filter(|c| c.revealed).count();
                let outcome = g.apply(GameEvent::Reveal {
                    row: i / g.cols(),
                    col: i % g.cols(),
                });
                assert_eq!(outcome, Outcome::Reveal);
                let after = g.cells.iter().filter(|c| c.revealed).count();
                assert!(after > before);
                break 'outer;
            }
        }
    }

    #[test]
    fn chord_con_flags_incumplidas_no_hace_nada() {
        let mut g = beginner(5);
        g.apply(GameEvent::Reveal { row: 1, col: 1 });
        // Encuentra un número revelado sin bandear sus minas vecinas.
        for i in 0..g.cells() {
            let c = &g.cells[i];
            if !c.revealed || c.mine || c.neighbors == 0 {
                continue;
            }
            let flags = g
                .neighbor_indices(i)
                .iter()
                .filter(|&&n| g.cells[n].flagged)
                .count();
            if flags == c.neighbors as usize {
                continue;
            }
            let revealed_before = g.cells.iter().filter(|x| x.revealed).count();
            let outcome = g.apply(GameEvent::Reveal {
                row: i / g.cols(),
                col: i % g.cols(),
            });
            // Al aplicarse como "Reveal" sobre un número con banderas
            // incumplidas, el motor lo trata como chord inoperante.
            assert_eq!(outcome, Outcome::None);
            assert_eq!(
                g.cells.iter().filter(|x| x.revealed).count(),
                revealed_before
            );
            return;
        }
    }

    #[test]
    fn chord_puede_derrotar() {
        // Busca un número 2 con 1 vecina-oculta mina y 1 vecina-oculta segura,
        // bandea solo la segura y el chord debe abrir la mina.
        'outer: for seed in 0..2000u64 {
            let mut g = beginner(seed);
            g.apply(GameEvent::Reveal { row: 2, col: 2 });
            for i in 0..g.cells() {
                let c = &g.cells[i];
                if !c.revealed || c.mine || c.neighbors != 2 {
                    continue;
                }
                let hidden: Vec<usize> = g
                    .neighbor_indices(i)
                    .iter()
                    .copied()
                    .filter(|&n| !g.cells[n].revealed)
                    .collect();
                let mines: Vec<usize> = hidden
                    .iter()
                    .copied()
                    .filter(|&n| g.cells[n].mine)
                    .collect();
                let safe: Vec<usize> = hidden
                    .iter()
                    .copied()
                    .filter(|&n| !g.cells[n].mine)
                    .collect();
                if mines.len() != 1 || safe.len() != 1 {
                    continue;
                }
                // Bandea la segura (1 bandera < 2) → no chord; ahora bandea la mina (2 banderas == 2) → chord.
                g.apply(GameEvent::Flag {
                    row: safe[0] / g.cols(),
                    col: safe[0] % g.cols(),
                });
                g.apply(GameEvent::Flag {
                    row: mines[0] / g.cols(),
                    col: mines[0] % g.cols(),
                });
                let outcome = g.apply(GameEvent::Reveal {
                    row: i / g.cols(),
                    col: i % g.cols(),
                });
                assert_eq!(outcome, Outcome::Lost);
                break 'outer;
            }
        }
    }

    // ------------------------------------------------------ victoria

    #[test]
    fn victoria_con_primer_click_en_tablero_pequeno() {
        // 3x3 con 1 mina: si la mina no es vecina del corner pulsado, el primer
        // click inunda todo lo que no es mina y la partida se gana.
        let diff = Difficulty::Custom(crate::difficulty::Custom::new(3, 3, 1).unwrap());
        for seed in 0..200u64 {
            let mut g = Game::new(diff, seed);
            let outcome = g.apply(GameEvent::Reveal { row: 0, col: 0 });
            if outcome == Outcome::Won {
                // Todas las minas auto-bandeadas y timer detenido.
                assert_eq!(g.flag_count(), 1);
                assert!(!g.timer.is_running());
                return;
            }
        }
        panic!("no hubo victoria en 200 semillas");
    }

    #[test]
    fn victoria_con_una_partida_real_completa() {
        // Resuelve una partida Iniciado jugando solo celdas seguras
        // (usando el conocimiento completo del tablero) y termina en victoria.
        let mut g = beginner(1234);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        loop {
            if g.state() == GameState::Won {
                break;
            }
            let safe = g
                .cells
                .iter()
                .enumerate()
                .filter(|(_, c)| !c.mine && !c.revealed && !c.flagged)
                .map(|(i, _)| i)
                .next();
            let Some(i) = safe else {
                panic!("sin celdas seguras sin revelar y sin victoria");
            };
            g.apply(GameEvent::Reveal {
                row: i / g.cols(),
                col: i % g.cols(),
            });
        }
        assert_eq!(g.state(), GameState::Won);
        assert_eq!(g.flag_count(), 10);
        assert!(!g.timer.is_running());
    }

    // ------------------------------------------------------ fin de partida

    #[test]
    fn tras_el_fin_no_hay_acciones() {
        let mut g = beginner(3);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        let mine = g.mine_indices()[0];
        g.apply(GameEvent::Reveal {
            row: mine / g.cols(),
            col: mine % g.cols(),
        });
        assert_eq!(g.state(), GameState::Lost);
        assert_eq!(g.time(), 0); // el timer apenas arrancó

        for _ in 0..3 {
            g.apply(GameEvent::Tick);
        }
        assert_eq!(g.time(), 0, "el timer debe quedar congelado");
        let hidden = find_cell(&g, |c| !c.revealed && !c.flagged);
        assert_eq!(
            g.apply(GameEvent::Reveal {
                row: hidden.0,
                col: hidden.1
            }),
            Outcome::None
        );
        assert_eq!(
            g.apply(GameEvent::Flag {
                row: hidden.0,
                col: hidden.1
            }),
            Outcome::None
        );
    }

    #[test]
    fn banderas_erroneas_se_marcan() {
        let mut g = beginner(3);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        // Bandea una celda revelada? no: bandea una oculta que sabemos que no es mina.
        let (r, c) = find_cell(&g, |c| !c.mine && !c.revealed);
        g.apply(GameEvent::Flag { row: r, col: c });
        let mines = g.mine_indices();
        let mine = mines.iter().find(|&&i| !g.cells[i].flagged).unwrap();
        g.apply(GameEvent::Reveal {
            row: mine / g.cols(),
            col: mine % g.cols(),
        });
        assert_eq!(g.display(r, c), Some(DisplayState::WrongFlag));
    }

    // ------------------------------------------------------ temporizador y contador

    #[test]
    fn el_timer_arranca_con_el_primer_click() {
        let mut g = beginner(1);
        for _ in 0..10 {
            g.apply(GameEvent::Tick);
        }
        assert_eq!(g.time(), 0, "sin primer click, el timer no corre");
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        for _ in 0..10 {
            g.apply(GameEvent::Tick);
        }
        assert_eq!(g.time(), 10);
    }

    #[test]
    fn el_display_se_topa_en_999() {
        let mut g = beginner(1);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        for _ in 0..1500 {
            g.apply(GameEvent::Tick);
        }
        assert_eq!(g.time(), 1500);
        assert_eq!(g.time_display(), 999);
    }

    #[test]
    fn el_contador_admite_negativos() {
        let mut g = beginner(1); // 10 minas
        for i in 0..12 {
            // Bandea celdas distintas (el tablero tiene 81 celdas).
            g.apply(GameEvent::Flag {
                row: i % g.rows(),
                col: i / g.rows(),
            });
        }
        assert_eq!(g.flag_count(), 12);
        assert_eq!(g.mines_remaining(), -2);
    }
}
