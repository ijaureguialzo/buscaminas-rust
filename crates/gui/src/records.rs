//! Récords: mejor tiempo por dificultad, persistidos en JSON local.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Record {
    time: u32,
    date: String,
}

#[derive(Serialize, Deserialize, Default)]
struct File {
    records: BTreeMap<String, Record>,
}

/// Almacén de récords.
pub struct Records {
    file: File,
    path: PathBuf,
    /// Último nuevo récord: `(clave, segundos)` para el diálogo de aviso.
    pub last: Option<(String, u32)>,
}

impl Records {
    /// Carga los récords; un archivo ausente o corrupto da récords vacíos.
    pub fn load() -> Self {
        let path = config_dir().join("records.json");
        let file = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<File>(&s).ok())
            .unwrap_or_default();
        Self {
            file,
            path,
            last: None,
        }
    }

    pub fn save(&self) {
        if let Some(dir) = self.path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(
            &self.path,
            serde_json::to_string_pretty(&self.file).unwrap_or_default(),
        );
    }

    /// Mejor tiempo registrado para la clave dada.
    pub fn best(&self, key: &str) -> Option<u32> {
        self.file.records.get(key).map(|r| r.time)
    }

    /// Registra una victoria; si mejora (o crea) el récord, lo marca como nuevo.
    pub fn note_win(&mut self, key: &str, time: u32) {
        let improved = match self.file.records.get(key) {
            None => true,
            Some(r) => time < r.time,
        };
        if improved {
            let date = chrono::Local::now().format("%Y-%m-%d").to_string();
            self.file
                .records
                .insert(key.to_owned(), Record { time, date });
            self.last = Some((key.to_owned(), time));
            self.save();
        }
    }

    /// Consume el aviso de nuevo récord pendiente (para abrir el diálogo).
    pub fn take_new_record(&mut self) -> Option<(String, u32)> {
        self.last.take()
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

    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// Directorio temporal único por llamada (los tests corren en paralelo).
    fn fake() -> (Records, PathBuf) {
        let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("buscaminas-test-{}-{}", std::process::id(), n));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("records.json");
        let mut file = File::default();
        file.records.insert(
            "beginner".into(),
            Record {
                time: 87,
                date: "2026-01-01".into(),
            },
        );
        fs::write(&path, serde_json::to_string(&file).unwrap()).unwrap();
        let mut r = Records {
            file: File::default(),
            path: path.clone(),
            last: None,
        };
        // Carga desde el archivo.
        let loaded = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<File>(&s).ok())
            .unwrap();
        r.file = loaded;
        (r, path)
    }

    #[test]
    fn carga_desde_archivo() {
        let (r, _p) = fake();
        assert_eq!(r.best("beginner"), Some(87));
        assert_eq!(r.best("expert"), None);
    }

    #[test]
    fn nuevo_record_si_mejora() {
        let (mut r, _p) = fake();
        r.note_win("beginner", 90);
        assert!(r.take_new_record().is_none(), "90 > 87: no es récord");
        r.note_win("beginner", 80);
        assert_eq!(r.take_new_record(), Some(("beginner".into(), 80)));
        assert_eq!(r.best("beginner"), Some(80));
    }

    #[test]
    fn primer_victoria_crea_record() {
        let (mut r, _p) = fake();
        r.note_win("custom-8x8x12", 31);
        assert_eq!(r.take_new_record(), Some(("custom-8x8x12".into(), 31)));
    }

    #[test]
    fn archivo_corrupto_da_vacios() {
        let dir = std::env::temp_dir().join(format!("buscaminas-corrupt-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("records.json");
        fs::write(&path, "{no es json").unwrap();
        let mut r = Records {
            file: File::default(),
            path: path.clone(),
            last: None,
        };
        let file = fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<File>(&s).ok())
            .unwrap_or_default();
        r.file = file;
        assert!(r.file.records.is_empty());
        assert!(r.last.is_none());
    }
}
