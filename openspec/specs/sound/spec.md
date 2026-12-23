# sound Specification

## Purpose

Define los efectos de sonido del juego y su control, para que la experiencia conserve el sabor sonoro retro del buscaminas original.

## Requirements

### Requirement: Sonidos del juego
El juego SHALL reproducir un sonido en cada uno de estos eventos: celda abierta, bandera alternada, derrota (explosión) y victoria (fanfarria); cada sonido SHALL reproducirse una sola vez por evento.

#### Scenario: derrota
- **WHEN** el jugador pierde la partida
- **THEN** se reproduce el sonido de explosión una sola vez

#### Scenario: victoria
- **WHEN** el jugador gana la partida
- **THEN** se reproduce la fanfarria una sola vez

### Requirement: Sin sonido para acciones sin cambio
Las acciones que no cambian el tablero (pulsar una celda ya con bandera, o un chording que no revela nada) MUST NOT producir sonido.

#### Scenario: pulsar celda bandeadada
- **WHEN** el jugador hace click izquierdo en una celda que ya tiene bandera
- **THEN** no se reproduce ningún sonido

### Requirement: Silencio configurable
El jugador SHALL poder silenciar todos los sonidos desde la interfaz, y la elección SHALL persistir entre sesiones.

#### Scenario: silencio persistente
- **WHEN** el jugador activa el silencio, cierra la aplicación y vuelve a abrirla
- **THEN** el audio sigue silenciado

### Requirement: Funcionamiento sin dispositivo de audio
Si no hay dispositivo de audio disponible, el juego SHALL funcionar por completo sin audio y sin errores.

#### Scenario: entorno sin audio
- **WHEN** la aplicación se ejecuta en un sistema sin dispositivo de audio
- **THEN** el juego es completamente jugable y no muestra ningún error de audio
