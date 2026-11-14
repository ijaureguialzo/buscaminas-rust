# Tasks

## 1. Workspace y esqueleto

- [x] 1.1 Crear el workspace Cargo `buscaminas` con `crates/core` (lib, sin deps de UI) y `crates/gui` (bin) — verificar: `cargo check --workspace` sin errores
- [x] 1.2 Esqueleto de la GUI: ventana eframe mínima que abre, cierra y muestra un rectángulo — verificar: `cargo run -p buscaminas-gui` abre y cierra la ventana sin crashear
- [x] 1.3 Lint global: `rustfmt` y `clippy` en todo el workspace con cero avisos — verificar: `cargo fmt --check && cargo clippy --workspace --all-targets` limpio

## 2. Motor (`buscaminas-core`)

- [x] 2.1 Modelo de tablero y máquina de estados (espera/jugando/derrota/victoria) con `new_game(dificultad, seed)` — verificar: tests de construcción y transiciones de estado
- [x] 2.2 Dificultades: las 3 predefinidas (9x9/10, 16x16/40, 16x30/99) y custom con validación `1 <= minas < filas*columnas` — verificar: tests de aceptación y rechazo de parámetros
- [x] 2.3 Colocación de minas post-primer-click: excluye celda + 8 vecinas (caso límite `minas >= celdas−8`: solo la celda), RNG sembrado inyectable — verificar: tests de recuento, exclusión, y determinismo (misma semilla → mismo tablero)
- [x] 2.4 Apertura con inundación: celda con 0 revela la región conectada + frontera de números — verificar: tests de inundación (región, frontera, celda aislada)
- [x] 2.5 Banderas: alternar con el evento Flag, celda bandeadada no abre, no se bandea celda revelada — verificar: tests
- [x] 2.6 Chording: click sobre número con `flags == número` revela vecinas sin bandera, puede producir derrota; sin banderas correctas no hace nada — verificar: tests (con/sin banderas, chord que mata)
- [x] 2.7 Derrota: estado `derrota`, mina pulsada explotada, todas las minas reveladas, banderas erróneas marcadas, timer se congela — verificar: tests
- [x] 2.8 Victoria: todas las no-minas reveladas → minas auto-bandeadas, timer se congela, estado `victoria` — verificar: tests
- [x] 2.9 Temporizador: arranca en el primer click, tick por segundo, congelado en victoria/derrota, tope de visualización 999 — verificar: tests
- [x] 2.10 Contador de minas: `minas − banderas`, admite negativos — verificar: tests
- [x] 2.11 Tests de propiedades con jugador aleatorio: partidas completas aleatorias nunca dejan el motor en estado inconsistente (invariantes: minas colocadas, recuentos, fin alcanzable) — verificar: `cargo test -p buscaminas-core` verde

## 3. Piel 95 (`buscaminas-gui`, spec `classic-ui`)

- [ ] 3.1 Spike de fuente: obtener la fuente pixel 7x8 (extraer la original o pixel-font permissiva equivalente, verificando licencia), embebida y cargada en egui — verificar: la ventana renderiza dígitos en la fuente pixel
- [ ] 3.2 Módulo painter de la skin 95: paleta clásica como constantes y biseles 3D salientes/hundidos — verificar: un tablero de prueba se dibuja con biseles correctos (revisión visual)
- [ ] 3.3 Render de celdas 16 px: oculta (bisel saliente), revelada 0-8 (bisel hundido + 8 colores), bandera, mina, mina explotada (fondo rojo), mina con X — verificar: revisión visual contra la paleta del spec
- [ ] 3.4 Cabecera: LED rojo de 3 dígitos (contador y timer) + smiley con sus 4 estados — verificar: revisión visual de los 4 estados y de los valores 040/000 iniciales
- [ ] 3.5 Entrada de ratón: click izq abre/chorda, click der bandea, click en smiley = nueva partida, estado "pulsado" de la carita — verificar: comprobación manual de cada acción
- [ ] 3.6 Menú en ventana en castellano (Juego: Nueva, Iniciado, Intermedio, Experto, Custom, Salir; Ayuda: Cómo jugar, Acerca de) — verificar: comprobación manual de cada entrada
- [ ] 3.7 Escalado HiDPI entero (1x/2x/3x, mayor entero que cabe) — verificar: en pantalla Retina la UI se ve a 2x con píxeles nítidos, sin suavizado
- [ ] 3.8 Atajo "N" = nueva partida en la dificultad actual, desde cualquier estado — verificar: comprobación manual
- [ ] 3.9 Diálogo de dificultad custom con validación y arranque de partida — verificar: comprobación manual (válido arranca, inválido muestra error)
- [ ] 3.10 Visuales de fin de partida: fondo rojo en la mina pulsada, auto-bandeado en victoria, carita *cool* — verificar: comprobación manual de victoria y derrota

## 4. Sonido (spec `sound`)

- [ ] 4.1 Spike de samples: sintetizar (8-bit) o tomar un set CC0 para click, bandera, explosión y fanfarria, embebidos en el binario — verificar: los 4 samples se cargan sin error
- [ ] 4.2 Reproductor rodio: un toque por evento, sin sonido en acciones sin cambio (celda ya bandeadada, chord inoperante) — verificar: comprobación manual con audio real
- [ ] 4.3 Fallback sin dispositivo de audio: reproductor no-op, juego completo sin errores — verificar: `cargo run` en un entorno headless (sin audio) sin crashear
- [ ] 4.4 Opción de silencio en la interfaz, persistida entre sesiones — verificar: silenciar, cerrar, reabrir → sigue silenciado

## 5. Récords (spec `records`)

- [ ] 5.1 Almacén `<config_dir>/buscaminas-rust/records.json` (clave por dificultad o custom, mejor tiempo + fecha) con lectura/escritura — verificar: tests de escritura/lectura y de archivo corrupto → récords vacíos sin crashear
- [ ] 5.2 Registro al ganar + diálogo "nuevo récord" con el tiempo, solo si mejora/crea el récord — verificar: comprobación manual (primera victoria, victoria mejor, victoria peor)

## 6. Empaquetado (spec `packaging`)

- [ ] 6.1 Icono de smiley estilo 95 en los 3 formatos: `.icns` (macOS), `.ico` (Windows), PNG (Debian) — verificar: los artefactos muestran el icono en cada plataforma
- [ ] 6.2 Bundling con tauri-bundler: `.app` (firma ad-hoc, metadatos), `.exe` + zip, `.deb` (`.desktop` con nombre en castellano) — verificar: build local produce `Buscaminas.app` ejecutable con doble click en esta Mac
- [ ] 6.3 CI en GitHub Actions con matriz macOS arm64 / Ubuntu / Windows: `cargo test` + `cargo build --release` + bundle + artifacts descargables — verificar: pipeline verde con los 3 artefactos descargables
- [ ] 6.4 Release por etiqueta con los 3 artefactos — verificar: tag de prueba genera la release con .app, .exe (zip) y .deb

## 7. Pulido y verificación final

- [ ] 7.1 Pase manual completo en macOS: 3 dificultades + custom, victoria, derrota, récords, sonido, menú, atajo N, escala Retina — verificar: checklist de los specs `classic-ui`, `sound` y `records` sin incumplimientos
- [ ] 7.2 README: qué es, cómo compilar y ejecutar en las 3 plataformas, instalación, captura de pantalla con la piel 95, texto en castellano — verificar: seguir el README desde cero en esta Mac y que funcione
- [ ] 7.3 Revisión final de calidad: `cargo fmt --check` y `cargo clippy --workspace --all-targets` limpios, tests del workspace al 100 % — verificar: comandos limpios en CI

## Workflow follow-up

- Archivar el cambio con `openspec-archive-change` una vez implementadas todas las tareas (sincroniza las 5 specs a `openspec/specs/`).
- Si el spike 3.1 elige una fuente distinta de la original, actualizar el Open Questions de `design.md` en el archivo.
