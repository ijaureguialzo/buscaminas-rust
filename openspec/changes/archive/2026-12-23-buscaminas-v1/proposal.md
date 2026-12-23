# Proposal

## Why

Queremos un clon fiel del buscaminas clásico (Windows 95) escrito en Rust: mismo look (biseles, LED, carita, fuente pixel), pero con las reglas cómodas de la era Win10, jugable en macOS, Debian y Windows desde un mismo código base.

## What Changes

Proyecto *greenfield*: todo es nuevo.

- Workspace Cargo de dos crates: `buscaminas-core` (lógica pura del juego, sin dependencias de UI, determinista y unit-testeable) y `buscaminas-gui` (frontal egui/eframe con la piel de 95).
- Motor de reglas modernas (Win10): el primer click siempre abre una inundación (vecindad segura), chording con click simple, carita *cool* en victoria.
- 3 dificultades clásicas (Iniciado 9x9/10, Intermedio 16x16/40, Experto 16x30/99) + dificultad custom (filas × columnas × minas).
- Piel 95: paleta plateada, biseles 3D, 8 colores de números, celdas de 16 px, fuente pixel 7x8, contadores LED, smiley con 4 estados, menú en ventana en castellano.
- Entrada: click izquierdo (abrir/chord), click derecho (bandera), atajo "N" (nueva partida), escalado entero 1x/2x/3x para pantallas HiDPI/Retina.
- Sonido: click, bandera, explosión y fanfarria (rodio/cpal), con silencio opcional.
- Récords: mejor tiempo por dificultad, persistente en archivo local, con aviso de nuevo récord.
- Empaquetado multiplataforma: `.app` (macOS arm64, firma ad-hoc), `.exe` portable (Windows x86_64), `.deb` (Debian amd64) + CI con matriz de 3 sistemas.

Fuera de alcance v1: móvil/táctil, multiplataforma táctil, temas además del 95, binario universal Mac, instalador NSIS, firma con Developer ID, binario estático musl, arm64 en Windows, i18n además de castellano, modo multijugador/red.

## Capabilities

### New Capabilities

- `game-engine`: reglas del juego (colocación de minas post-primer-click, abrir, banderas, chording, victoria, derrota, timer, contador, dificultades y custom) como lógica pura y determinista.
- `classic-ui`: interfaz con piel de 1995 (paleta, biseles, fuente pixel, LED, smiley, menú, entrada, escalado HiDPI) en castellano.
- `sound`: efectos de sonido (click, bandera, explosión, fanfarria) y control de silencio.
- `records`: récords de mejor tiempo por dificultad, persistidos localmente, con aviso de nuevo récord.
- `packaging`: artefactos distribuibles por plataforma (.app, .exe, .deb) y CI con matriz de 3 sistemas operativos.

### Modified Capabilities

(ninguna: el proyecto no tiene specs existentes)

## Impact

- Código nuevo desde cero: `Cargo.toml` (workspace), `crates/core`, `crates/gui`, recursos (icono, fuente, samples de audio).
- Dependencias nuevas: `eframe`/`egui`, `rand`, `rodio`/`cpal`, `dirs`, `tauri-bundler`, JSON para récords.
- CI nueva: GitHub Actions (matriz macOS arm64 / Ubuntu / Windows, test + build + package + artifacts, release por tag).
- Sin sistemas existentes que afectar: el repo solo contiene OpenSpec y el README.
