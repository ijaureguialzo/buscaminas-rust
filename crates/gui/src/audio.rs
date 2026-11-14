//! Sonido: 4 samples 8-bit embebidos, reproducidos con rodio (backend del sistema).

use std::fs;
use std::io::Cursor;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Samples OGG/WAV sintetizados (8 bits, mono, 22050 Hz), embebidos en el binario.
static CLICK: &[u8] = include_bytes!("../assets/sounds/click.wav");
static FLAG: &[u8] = include_bytes!("../assets/sounds/flag.wav");
static BOOM: &[u8] = include_bytes!("../assets/sounds/boom.wav");
static FANFARE: &[u8] = include_bytes!("../assets/sounds/fanfare.wav");

/// Sonidos disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSound {
    /// Celda abierta.
    Click,
    /// Bandera colocada o retirada.
    Flag,
    /// Derrota.
    Boom,
    /// Victoria.
    Fanfare,
}

#[derive(Serialize, Deserialize, Default)]
struct Settings {
    #[serde(default)]
    muted: bool,
}

/// Reproductor de la aplicación.
pub struct Audio {
    muted: bool,
    path: PathBuf,
    sink: Option<rodio::MixerDeviceSink>,
    players: Vec<rodio::Player>,
}

impl Audio {
    /// Abre el backend de audio del sistema; si no hay dispositivo,
    /// el audio es un no-op (el juego funciona igual).
    pub fn new() -> Self {
        let path = config_dir().join("settings.json");
        let muted = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .map(|s| s.muted)
            .unwrap_or(false);
        let sink = rodio::DeviceSinkBuilder::open_default_sink().ok();
        Self {
            muted,
            path,
            sink,
            players: Vec::new(),
        }
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        self.save();
    }

    fn save(&self) {
        if let Some(dir) = self.path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(
            &self.path,
            serde_json::to_string(&Settings { muted: self.muted }).unwrap_or_default(),
        );
    }

    /// Reproduce un sonido una sola vez (no-op si está silenciado o sin dispositivo).
    pub fn play(&mut self, sound: AudioSound) {
        if self.muted {
            return;
        }
        let Some(sink) = &self.sink else {
            return;
        };
        let data = match sound {
            AudioSound::Click => CLICK,
            AudioSound::Flag => FLAG,
            AudioSound::Boom => BOOM,
            AudioSound::Fanfare => FANFARE,
        };
        if let Ok(player) = rodio::play(sink.mixer(), Cursor::new(data)) {
            self.players.push(player);
        }
        // Los samples duran < 1 s: libera los que ya han terminado.
        self.players.retain(|p| !p.empty());
    }
}

fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("buscaminas-rust")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_no_crashea_sin_audio() {
        let _a = Audio::new();
    }

    #[test]
    fn samples_se_cargan() {
        for (name, data) in [
            ("click", CLICK),
            ("flag", FLAG),
            ("boom", BOOM),
            ("fanfare", FANFARE),
        ] {
            assert!(data.len() > 44, "sample {name} demasiado corto");
            assert_eq!(&data[0..4], b"RIFF", "sample {name} no es RIFF/WAV");
        }
    }
}
