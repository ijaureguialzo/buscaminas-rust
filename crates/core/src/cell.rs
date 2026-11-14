/// Una celda del tablero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cell {
    /// Contiene una mina (solo válido tras la colocación de minas).
    pub mine: bool,
    /// Ha sido abierta por el jugador.
    pub revealed: bool,
    /// Tiene bandera colocada por el jugador.
    pub flagged: bool,
    /// Número de minas vecinas (calculado al colocar las minas).
    pub neighbors: u8,
}
