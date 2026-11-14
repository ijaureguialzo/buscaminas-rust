# Buscaminas

Clon multiplataforma de Buscaminas con la **estética de Windows 95** y las
**reglas cómodas de Windows 10**, escrito en Rust.

![Buscaminas](docs/screenshot.png)

## Características

- **Piel de 1995**: biselado 3D, fuente pixel, contadores LED de 3 dígitos,
  smiley con 4 estados (neutral, apretado, muerto, *cool* al ganar).
- **Reglas de Win10**: la primera apertura nunca explota (coloca las minas
  evitando la celda pulsada y sus vecinas, y abre la inundación) y el
  *chording* se hace con un solo clic.
- **Dificultades**: Novato (9×9, 10), Intermedio (16×16, 40), Experto
  (16×30, 99) y **custom** (hasta 99×99) desde el menú.
- **Menú en castellano**: Juego (nueva partida, dificultades, salir) y
  Ayuda (sonido, cómo jugar, acerca de).
- **Récords locales**: mejor tiempo por dificultad, guardados en
  `<config>/buscaminas-rust/records.json`.
- **Sonido 8-bit**: clic, bandera, explosión y fanfarria, con silencio
  persistente.
- **Atajo N**: nueva partida.
- **HiDPI**: escalado entero (1×/2×/3×) para nítido pixel-perfect.

## Estructura

| Crate | Descripción |
|---|---|
| `crates/core` (`buscaminas-core`) | Motor de juego puro y determinista: tablero, minas, inundación, chording, temporizador, dificultades. Sin dependencias de UI. |
| `crates/gui` (`buscaminas-gui`, bin `buscaminas`) | Interfaz egui con la piel 95, audio (rodio), récords e icono. |
| `crates/bundler` (`buscaminas-bundler`) | Empaquetador: `.app` (firma ad-hoc), `.exe` + zip portable, `.deb`. |

## Compilar y ejecutar

Se necesita **Rust estable ≥ 1.95** (la interfaz usa egui 0.37).

### macOS

```console
$ cargo run -p buscaminas-gui --release
```

En Linux el backend de audio necesita las cabeceras de ALSA:
`sudo apt install libasound2-dev pkg-config` (o el equivalente de tu distro).
En Windows no hace falta nada más.

### Empaquetado

```console
# 1) compila el juego y el empaquetador
cargo build --release -p buscaminas-gui -p buscaminas-bundler

# 2) genera el artefacto de la plataforma actual
#    macOS   → target/release/bundle/macos/Buscaminas.app (firmado ad-hoc)
#    Windows → target/release/bundle/Buscaminas-<v>-windows-x86_64.zip
#    Linux   → target/release/bundle/deb/Buscaminas_<v>_<arch>.deb
ICONS=""
for f in crates/gui/assets/icon/*; do ICONS="$ICONS --icon $(pwd)/$f"; done
./target/release/buscaminas-bundler \
    --out target/release --bin buscaminas --version 0.1.0 $ICONS
```

La CI (`.github/workflows/ci.yml`) compila, prueba y empaqueta en una matriz
de tres sistemas (macOS arm64, Ubuntu amd64, Windows x86_64) y, ante una
etiqueta `v<versión>`, publica una release con los tres artefactos.

## Licencia

Apache-2.0. Fuente pixel: [Press Start 2P](https://fonts.google.com/specimen/Press+Start+2P)
(SIL OFL).
