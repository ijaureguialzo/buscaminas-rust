# Design

## Context

Proyecto greenfield (ver `proposal.md`): no hay código, solo OpenSpec. Restricciones que condicionan el diseño:

- Tres plataformas objetivo: macOS arm64, Windows x86_64, Debian amd64.
- Look 95 pixel-perfect (biseles, LED, fuente pixel) → exige dibujado custom, no widgets genéricos.
- Reglas Win10 (motor) con piel 95 (visual).
- UI en castellano.
- Máquina de desarrollo: macOS arm64, Rust 1.99 (Homebrew, sin rustup).

## Goals / Non-Goals

**Goals:**

- Lógica del juego 100% pura y determinista, probable sin abrir una ventana.
- Piel 95 nítida en cualquier densidad de pantalla (escalado entero).
- Artefactos instalables/ejecutables para las 3 plataformas desde CI.
- Un solo binario por plataforma, sin runtime nativo que bundlear.

**Non-Goals:**

- Táctil/móvil como objetivo de primera clase (el click derecho vía press largo ya "funciona" gratis).
- Temas visuales además del 95, accesibilidad avanzada, multijugador, red.
- Rendimiento extremo: los tamaños máximos (16x30) son triviales para cualquier backend.

## Decisions

### D1. Framework GUI: egui (eframe)

**Decisión:** `eframe` (ventana + loop) con `egui` como canvas; toda la piel 95 se dibuja con el `Painter`/`Shape` de egui.

**Racional:** el look 95 es pixel-perfect (biseles 1 px, LED, carita): egui permite pintar rectángulos, polígonos y glifos con control exacto, sin runtime nativo, y su backend (winit + glow/softbuffer) es el de menor fricción cross-platform. Empaque = un binario por OS.

**Alternativas descartadas:**
- *Slint*: muy bueno, pero su modelo declarativo hace el pixel-perfect de biseles/LED más torpe.
- *Iced*: arquitectura Elm, estética moderna; lo más incómodo para skin clásica.
- *gtk-rs*: en Windows requiere empaquetar el runtime GTK y su look no es el de Win95.
- *gpui*: demasiado joven para ser el cimiento de v1.

### D2. Arquitectura: workspace de 2 crates

```
buscaminas/               (workspace)
├── crates/core/          "buscaminas-core": lógica pura, cero deps de UI
└── crates/gui/           "buscaminas-gui": eframe + piel 95 + audio + records
```

- `core` expone una máquina de estados: `new_game(dificultad, seed)`, eventos `Reveal(r,c) | Flag(r,c) | Chord(r,c)`, consultas (estado, celdas, timer, contador, resultado) y la generación de minas con RNG sembrado inyectable (`rand`).
- `gui` es un consumidor: traduce eventos de egui a eventos de core, dibuja la skin, y posee audio, récords, menú e icono.
- **Racional:** las reglas (flood, chord, primer click seguro, casos límite) son donde viven los bugs → densidad de tests en `core` con RNG determinista. El GUI es descartable/reemplazable sin tocar reglas.

### D3. Motor de reglas (Win10)

- Minas se generan **después** del primer click: se excluye la celda clicada + sus 8 vecinas. Caso límite (custom muy denso, `minas >= celdas − 8`): se excluye solo la celda clicada; el primer click puede ser un número, no una inundación.
- **Chord**: click simple sobre número revelado con `flags vecinas == número` → revela todas las vecinas no banderadas (puede producir derrota).
- **Victoria**: todas las no-minas reveladas → auto-bandeado de minas, estado `victoria`, timer se congela.
- **Derrota**: la mina pulsada se muestra explotada, se revelan todas las minas, las flags erróneas se marcan con X, timer se congela.
- **Timer**: arranca en el primer click, tick por segundo, tope de visualización 999.
- **Contador**: `minas − flags` (admite negativos).
- **Racional:** reglas cómodas de 2024 con estética 1995 (acordado con el usuario); el kernel es clásico puro.

### D4. Fuente y escalado

- Fuente pixel 7x8 (o compatible) embebida con `include_bytes!` y cargada en egui; se usa para números, LED y textos de menú para consistencia total.
- HiDPI: `pixels_per_point` en pasos **enteros** (1x/2x/3x), elegido como el mayor entero que cabe en la ventana; toda la geometría parte de la celda base de 16 px. El pixel-art nunca se suaviza.

### D5. Audio: rodio/cpal

- Samples OGG/WAV embebidos; `rodio` sobre `cpal` usa los backends de sistema (CoreAudio, WASAPI, ALSA) — nada que bundlear.
- Si no hay dispositivo, el reproductor es un *no-op* (headless/CI no rompe). El mute se guarda en el archivo de ajustes.

### D6. Récords: JSON en config dir

- `<config_dir>/buscaminas-rust/records.json`: mapa `clave → {mejor_tiempo, fecha}`; clave = id de dificultad predefinida o `custom-{r}x{c}x{m}`.
- Archivo corrupto → se archiva una copia de seguridad y se arranca con récords vacíos (nunca crash).
- `dirs` para la ruta por plataforma.

### D7. Empaquetado: tauri-bundler + CI matriz

- `tauri-bundler` genera `.app` (firmado ad-hoc), `.exe`/zip y `.deb` (con `.desktop` e icono) desde metadata de un único `tauri.conf`-like por crate gui.
- GitHub Actions: matriz `macos-latest` (arm64) / `ubuntu-24.04` / `windows-latest`; en cada una `cargo test` → `cargo build --release` → bundle → artifacts. Con tag de versión → GitHub Release con los 3 artefactos.
- El `.exe` se compila **en el runner de Windows** (no cross desde Mac): evita toolchains msvc en la máquina local.
- Firma ad-hoc en macOS: doble click local OK; en otros Macs, "derecho → Abrir". Developer ID/notarización queda fuera de v1.

### D8. Idioma de la UI

- Todos los strings visibles (menús, diálogos, acerca, aviso de récord) en castellano, centralizados en un módulo `i18n` (aunque solo exista un idioma).

## Risks / Trade-offs

- **[egui custom drawing es verboso]** → skin centralizada en un solo módulo painter con la paleta 95 como constantes; se acepta la verbosidad a cambio de control pixel-perfect.
- **[Fuente 7x8: proveniencia/licencia]** → spike al inicio de la skin: extraer la del binario original vs. pixel-font permissiva de reemplazo; si la original tiene problemas de licencia, usamos la alternativa (ver Open Questions).
- **[ALSA/PipeWire en Debian]** → rodio soporta ALSA; en CI (headless) el audio es no-op; se valida la reproducción manualmente en una máquina real.
- **[tauri-bundler en mantenimiento]** → suficiente para 3 formatos; plan B es ensamblar el `.app` y el `.deb` con scripts propios (son simples).
- **[Glibc en el .deb]** → se compila en el runner Ubuntu de la generación objetivo; se documenta la versión mínima de Debian soportada.
- **[Pixel-perfect en 3 sistemas]** → los biseles se definen en geometría entera (sin subpíxel) y se prueban con screenshots de referencia en la CI manual.

## Migration Plan

No aplica (greenfield): sin datos ni releases previas. La CI se activa con el primer tag; la estrategia de rollback es "tag anterior".

## Open Questions

(Resueltas durante la implementación)

- **Fuente 7x8**: se usa `PressStart2P-Regular.ttf` (SIL OFL, de google/fonts), embebida en `crates/gui/assets/fonts/` con su `OFL.txt`. Pixel-font permissiva equivalente a la original; cubre el castellano (á é í ó ú ñ ¡ ¿).
- **Samples de sonido**: sintetizados 8-bit (onda cuadrada + ruido, 22 kHz) con un script Python determinista; los cuatro WAV (`click`, `flag`, `boom`, `fanfare`) se versionan en `crates/gui/assets/sounds/`. Sin dependencias externas ni temas de licencia.
- **API egui 0.37**: `Pos2`/`Vec2` son tipos distintos; `Painter::rect_filled` toma 3 args; los menús y diálogos se pintan en `Order::Foreground` porque el `CentralPanel` reordena las formas de su capa.
