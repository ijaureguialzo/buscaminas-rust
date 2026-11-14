/// Temporizador de la partida: segundos transcurridos mientras la partida está viva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timer {
    elapsed: u32,
    running: bool,
}

impl Timer {
    /// Máximo valor mostrado (los LED tienen 3 dígitos).
    pub const DISPLAY_CAP: u32 = 999;

    pub fn new() -> Self {
        Self {
            elapsed: 0,
            running: false,
        }
    }

    pub fn start(&mut self) {
        self.running = true;
    }

    pub fn stop(&mut self) {
        self.running = false;
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Un segundo ha pasado: solo cuenta si la partida está viva.
    pub fn tick(&mut self) {
        if self.running {
            self.elapsed = self.elapsed.saturating_add(1);
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Segundos transcurridos (sin tope).
    pub fn elapsed(&self) -> u32 {
        self.elapsed
    }

    /// Segundos para mostrar, topados en 999.
    pub fn display(&self) -> u32 {
        self.elapsed.min(Self::DISPLAY_CAP)
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_cuenta_mientras_corre() {
        let mut t = Timer::new();
        t.tick();
        assert_eq!(t.elapsed(), 0);
        t.start();
        t.tick();
        t.tick();
        assert_eq!(t.elapsed(), 2);
        t.stop();
        t.tick();
        assert_eq!(t.elapsed(), 2);
    }

    #[test]
    fn display_se_topa_en_999() {
        let mut t = Timer::new();
        t.start();
        for _ in 0..1500 {
            t.tick();
        }
        assert_eq!(t.elapsed(), 1500);
        assert_eq!(t.display(), 999);
    }

    #[test]
    fn reset_vuelve_a_cero() {
        let mut t = Timer::new();
        t.start();
        t.tick();
        t.reset();
        assert!(!t.is_running());
        assert_eq!(t.elapsed(), 0);
    }
}
