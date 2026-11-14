//! Tests de propiedades: un jugador aleatorio juega partidas completas y el
//! motor nunca queda en un estado inconsistente.

use buscaminas_core::{Difficulty, Game, GameEvent, GameState};
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

fn random_difficulty(rng: &mut StdRng) -> Difficulty {
    match rng.random_range(0..4) {
        0 => Difficulty::Beginner,
        1 => Difficulty::Intermediate,
        2 => Difficulty::Expert,
        // Custom densas e irregulares: de 2x2 a 12x12.
        _ => {
            let rows = rng.random_range(2..=12);
            let cols = rng.random_range(2..=12);
            let cells = rows * cols;
            let mines = rng.random_range(1..cells);
            Difficulty::Custom(
                buscaminas_core::Custom::new(rows, cols, mines).expect("custom válida"),
            )
        }
    }
}

/// Invariantes del motor que deben cumplirse tras cada paso.
fn check_invariants(g: &Game) {
    let mines_placed = g.mine_indices().len();
    match g.state() {
        GameState::Waiting => {
            assert_eq!(mines_placed, 0, "en Waiting no hay minas colocadas");
            assert_eq!(g.time(), 0);
            assert!(!g.timer_running());
        }
        _ => {
            // Con el primer click las minas se colocan (o las posibles).
            assert!(
                mines_placed <= g.mines_total(),
                "minas colocadas ({mines_placed}) > totales ({})",
                g.mines_total()
            );
        }
    }
    if g.state() == GameState::Lost {
        assert!(g.exploded_cell().is_some());
        assert!(!g.timer_running());
        // Todas las minas visibles.
        for i in g.mine_indices() {
            assert!(g.is_revealed(i / g.cols(), i % g.cols()));
        }
    }
    if g.state() == GameState::Won {
        assert!(!g.timer_running());
        // No queda ninguna celda segura oculta.
        for r in 0..g.rows() {
            for c in 0..g.cols() {
                if !g.is_mine(r, c) {
                    assert!(g.is_revealed(r, c), "victoria con celda segura oculta");
                }
            }
        }
        // Todas las minas bandeadas (auto-bandeado), más posibles flags
        // extra del jugador en celdas sin mina.
        for i in g.mine_indices() {
            assert!(
                g.is_flagged(i / g.cols(), i % g.cols()),
                "victoria con mina sin bandera"
            );
        }
        assert!(g.flag_count() >= g.mines_total());
    }
    // El contador siempre es minas − banderas.
    assert_eq!(
        g.mines_remaining(),
        g.mines_total() as i32 - g.flag_count() as i32
    );
    // El display de tiempo nunca supera 999.
    assert!(g.time_display() <= 999);
}

/// Juega una partida al azar (abrir/bandear/clic en números) y verifica los
/// invariantes tras cada paso.
fn play_random_game(game_seed: u64) {
    let mut rng = StdRng::seed_from_u64(game_seed);
    let mut g = Game::new(random_difficulty(&mut rng), game_seed);
    check_invariants(&g);

    let max_steps = 10_000;
    for _ in 0..max_steps {
        match g.state() {
            GameState::Lost | GameState::Won => break,
            GameState::Waiting | GameState::Playing => {}
        }
        let r = rng.random_range(0..g.rows());
        let c = rng.random_range(0..g.cols());
        let event = match rng.random_range(0..10) {
            0..=4 => GameEvent::Reveal { row: r, col: c },
            5..=7 => GameEvent::Flag { row: r, col: c },
            _ => GameEvent::Tick,
        };
        g.apply(event);
        check_invariants(&g);
    }

    // Si no terminó, el jugador puede seguir hasta el final (máx. otros 10k).
    if matches!(g.state(), GameState::Waiting | GameState::Playing) {
        for _ in 0..10_000 {
            // Juega a ciegas hasta el final.
            let r = rng.random_range(0..g.rows());
            let c = rng.random_range(0..g.cols());
            g.apply(GameEvent::Reveal { row: r, col: c });
            check_invariants(&g);
            if matches!(g.state(), GameState::Lost | GameState::Won) {
                break;
            }
        }
    }
    check_invariants(&g);
}

#[test]
fn partidas_aleatorias_mantienen_los_invariantes() {
    for seed in 0..100u64 {
        play_random_game(seed);
    }
}

#[test]
fn una_partida_siempre_puede_terminar() {
    // Con juego perfecto (revelar solo celdas seguras) la partida acaba en
    // victoria, en cualquier dificultad.
    for game_seed in 0..30u64 {
        let mut rng = StdRng::seed_from_u64(game_seed + 7919);
        let mut g = Game::new(random_difficulty(&mut rng), game_seed);
        g.apply(GameEvent::Reveal { row: 0, col: 0 });
        let mut guard = 0;
        while matches!(g.state(), GameState::Waiting | GameState::Playing) {
            guard += 1;
            assert!(guard < 100_000, "partida sin terminar");
            let safe = (0..g.cells()).find(|&i| {
                g.cell(i)
                    .is_some_and(|c| !c.mine && !c.revealed && !c.flagged)
            });
            let Some(i) = safe else {
                // Sin celdas seguras ocultas, la partida debe estar terminada.
                break;
            };
            g.apply(GameEvent::Reveal {
                row: i / g.cols(),
                col: i % g.cols(),
            });
        }
        assert_eq!(g.state(), GameState::Won);
    }
}
