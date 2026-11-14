/// Parámetros de una dificultad custom: filas, columnas y número de minas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Custom {
    pub rows: usize,
    pub cols: usize,
    pub mines: usize,
}

impl Custom {
    /// Crea una dificultad custom, validando `1 <= minas < filas * columnas`.
    pub fn new(rows: usize, cols: usize, mines: usize) -> Result<Self, DifficultyError> {
        let cells = rows * cols;
        if mines == 0 || cells == 0 {
            return Err(DifficultyError::ZeroValue);
        }
        if mines >= cells {
            return Err(DifficultyError::TooManyMines { mines, cells });
        }
        Ok(Self { rows, cols, mines })
    }
}

/// Dificultad de una partida: las tres clásicas o una custom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    /// 9x9 con 10 minas.
    Beginner,
    /// 16x16 con 40 minas.
    Intermediate,
    /// 16x30 con 99 minas.
    Expert,
    /// Elegida por el jugador, validada en [`Custom::new`].
    Custom(Custom),
}

impl Difficulty {
    /// Dificultades predefinidas, en orden creciente.
    pub const PREDEFINED: [Difficulty; 3] = [
        Difficulty::Beginner,
        Difficulty::Intermediate,
        Difficulty::Expert,
    ];

    pub fn rows(&self) -> usize {
        match self {
            Difficulty::Beginner => 9,
            Difficulty::Intermediate => 16,
            Difficulty::Expert => 16,
            Difficulty::Custom(c) => c.rows,
        }
    }

    pub fn cols(&self) -> usize {
        match self {
            Difficulty::Beginner => 9,
            Difficulty::Intermediate => 16,
            Difficulty::Expert => 30,
            Difficulty::Custom(c) => c.cols,
        }
    }

    pub fn mines(&self) -> usize {
        match self {
            Difficulty::Beginner => 10,
            Difficulty::Intermediate => 40,
            Difficulty::Expert => 99,
            Difficulty::Custom(c) => c.mines,
        }
    }

    pub fn cells(&self) -> usize {
        self.rows() * self.cols()
    }

    /// Clave estable para identificar la dificultad (récords, ajustes).
    pub fn key(&self) -> String {
        match self {
            Difficulty::Beginner => "beginner".to_owned(),
            Difficulty::Intermediate => "intermediate".to_owned(),
            Difficulty::Expert => "expert".to_owned(),
            Difficulty::Custom(c) => format!("custom-{}x{}x{}", c.rows, c.cols, c.mines),
        }
    }
}

/// Error al construir una dificultad custom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifficultyError {
    /// Filas, columnas o minas son cero.
    ZeroValue,
    /// El número de minas debe ser estrictamente menor que el de celdas.
    TooManyMines { mines: usize, cells: usize },
}

impl std::fmt::Display for DifficultyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DifficultyError::ZeroValue => {
                write!(f, "filas, columnas y minas deben ser mayores que cero")
            }
            DifficultyError::TooManyMines { mines, cells } => {
                write!(
                    f,
                    "el número de minas ({mines}) debe ser menor que el de celdas ({cells})"
                )
            }
        }
    }
}

impl std::error::Error for DifficultyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predefinidas_tienen_los_valores_clasicos() {
        let b = Difficulty::Beginner;
        assert_eq!((b.rows(), b.cols(), b.mines()), (9, 9, 10));
        let i = Difficulty::Intermediate;
        assert_eq!((i.rows(), i.cols(), i.mines()), (16, 16, 40));
        let e = Difficulty::Expert;
        assert_eq!((e.rows(), e.cols(), e.mines()), (16, 30, 99));
    }

    #[test]
    fn custom_valida_rango_de_minas() {
        assert!(Custom::new(8, 8, 12).is_ok());
        assert_eq!(
            Custom::new(5, 5, 25),
            Err(DifficultyError::TooManyMines {
                mines: 25,
                cells: 25
            })
        );
        assert_eq!(Custom::new(5, 5, 0), Err(DifficultyError::ZeroValue));
        assert_eq!(Custom::new(0, 5, 3), Err(DifficultyError::ZeroValue));
    }

    #[test]
    fn custom_acepta_el_limite() {
        // 1 <= minas < filas*columnas: celdas-1 minas es válido.
        assert!(Custom::new(2, 2, 3).is_ok());
    }

    #[test]
    fn claves_estables() {
        assert_eq!(Difficulty::Beginner.key(), "beginner");
        assert_eq!(
            Difficulty::Custom(Custom::new(8, 8, 12).unwrap()).key(),
            "custom-8x8x12"
        );
    }
}
