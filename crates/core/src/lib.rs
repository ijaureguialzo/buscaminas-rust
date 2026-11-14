//! Lógica pura del buscaminas.
//!
//! Motor con reglas de la era Win10 (primer click siempre abre una inundación,
//! chording con click simple, carita *cool* en victoria), independiente de
//! cualquier interfaz y determinista mediante un generador aleatorio sembrado
//! inyectable.

mod cell;
mod difficulty;
mod game;
mod timer;

pub use cell::Cell;
pub use difficulty::{Custom, Difficulty, DifficultyError};
pub use game::{DisplayState, Game, GameEvent, GameState, Outcome};
pub use timer::Timer;
