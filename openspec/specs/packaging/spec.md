# packaging Specification

## Purpose

Define los artefactos distribuibles por plataforma (macOS, Windows, Debian) y la integración continua que construye, empaqueta y publica el juego en los tres sistemas.

## Requirements

### Requirement: Artefacto de macOS
La compilación SHALL producir un bundle `.app` para arm64 con icono y metadatos, firmado de forma *ad-hoc* y ejecutable con doble click en la máquina donde se construyó.

#### Scenario: .app ejecutable
- **WHEN** la CI compila en macOS
- **THEN** se produce un `Buscaminas.app` con icono de smiley, ejecutable localmente

### Requirement: Artefacto de Windows
La compilación SHALL producir un `.exe` portable para x86_64 (sin instalador) junto con un archivo zip de la aplicación, con su icono.

#### Scenario: .exe portable
- **WHEN** la CI compila en Windows
- **THEN** se produce un `buscaminas.exe` y su zip, ejecutables sin instalación

### Requirement: Artefacto de Debian
La compilación SHALL producir un paquete `.deb` para amd64 con icono y entrada `.desktop`, instalable con las herramientas habituales.

#### Scenario: .deb instalable
- **WHEN** un usuario instala el `.deb` en un sistema Debian amd64
- **THEN** la aplicación aparece en el menú de aplicaciones y se lanza al ejecutarla

### Requirement: Integración continua con matriz de 3 sistemas
La CI SHALL ejecutarse sobre una matriz de tres sistemas (macOS arm64, Ubuntu, Windows) y, en cada uno, SHALL correr la suite de pruebas y producir los artefactos de esa plataforma como archivos descargables; ante una etiqueta de versión, la CI SHALL publicar una release con los tres artefactos.

#### Scenario: validación de cambios
- **WHEN** se abre una petición de cambios
- **THEN** las pruebas se ejecutan en los 3 sistemas y su resultado determina la aceptación

#### Scenario: publicación de versión
- **WHEN** se publica una etiqueta de versión
- **THEN** se crea una release con el `.app`, el `.exe` (zip) y el `.deb`

### Requirement: Icono de aplicación
La aplicación SHALL usar un icono de smiley estilo 1995 en todos sus artefactos: `.icns` para macOS, `.ico` para Windows y PNG para Debian.

#### Scenario: icono consistente
- **WHEN** se construyen los artefactos de las 3 plataformas
- **THEN** cada uno lleva el mismo diseño de smiley en su formato de icono respectivo
