# records Specification

## Purpose

Persistir el mejor tiempo por dificultad y avisar al jugador cuando logra un nuevo récord, dando motivación local para mejorar.

## Requirements

### Requirement: Mejor tiempo por dificultad
El juego SHALL registrar el mejor (menor) tiempo de victoria para cada dificultad jugada: cada una de las 3 predefinidas y cada combinación custom de dimensiones × minas.

#### Scenario: primera victoria
- **WHEN** el jugador gana Intermedio en 87 segundos sin haber tenido récord previo
- **THEN** el récord de Intermedio pasa a ser 87 segundos

#### Scenario: tiempo peor que el récord
- **WHEN** el jugador gana Intermedio en 95 segundos existiendo un récord de 87
- **THEN** el récord se mantiene en 87 segundos

### Requirement: Aviso de nuevo récord
Cuando una victoria mejora (o crea) el récord de la dificultad jugada, el juego SHALL mostrar un mensaje de "nuevo récord" con el tiempo logrado.

#### Scenario: récord roto
- **WHEN** el jugador gana Iniciado en 31 segundos, superando el récord previo de 34
- **THEN** se muestra el mensaje de nuevo récord indicando 31 segundos

#### Scenario: sin récord
- **WHEN** el jugador gana Iniciado en 40 segundos existiendo un récord de 34
- **THEN** no se muestra ningún mensaje de nuevo récord

### Requirement: Persistencia local de récords
Los récords MUST guardarse en un archivo local en el directorio de configuración de la aplicación y SHALL recuperarse al arrancar; un archivo corrupto o ilegible MUST NOT hacer fallar el arranque: el juego arranca con récords vacíos.

#### Scenario: arranque con récords existentes
- **WHEN** el jugador abre la aplicación con un archivo de récords válido
- **THEN** los récords anteriores quedan disponibles en el juego

#### Scenario: archivo corrupto
- **WHEN** el archivo de récords contiene contenido no válido
- **THEN** el juego arranca sin récords y sin mostrar errores
