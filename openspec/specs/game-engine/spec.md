# game-engine Specification

## Purpose

Define las reglas puras del motor de buscaminas: tablero, colocación de minas, apertura, banderas, chording, victoria, derrota, temporizador, contadores y dificultades; determinista e independiente de la interfaz.

## Requirements

### Requirement: Dificultades predefinidas
El juego SHALL ofrecer las 3 dificultades clásicas: Iniciado (9x9, 10 minas), Intermedio (16x16, 40 minas) y Experto (16x30, 99 minas). La dificultad elegida SHALL determinar dimensiones y número de minas de cada partida nueva.

#### Scenario: empezar en Intermedio
- **WHEN** el jugador empieza una partida nueva en Intermedio
- **THEN** el tablero tiene 16x16 celdas y 40 minas

### Requirement: Dificultad custom
El juego SHALL permitir una dificultad custom con filas, columnas y minas elegidas por el usuario, aceptando únicamente `1 <= minas < filas*columnas`.

#### Scenario: custom válida
- **WHEN** el jugador crea una partida custom de 8x8 con 12 minas
- **THEN** el tablero tiene 64 celdas de las cuales 12 son minas

#### Scenario: custom inválida
- **WHEN** el jugador solicita 5x5 con 25 minas
- **THEN** el motor la rechaza con un error y la partida anterior se mantiene

### Requirement: Colocación de minas tras el primer click
Las minas MUST colocarse después del primer click, garantizando que la celda clicada y sus 8 vecinas queden libres; si el número de minas es mayor o igual que `celdas − 8`, SHALL garantizarse como mínimo que la celda clicada quede libre.

#### Scenario: vecindad segura
- **WHEN** el primer click cae en una celda de un tablero de 16x16 con 40 minas
- **THEN** la celda clicada y todas sus vecinas no contienen minas

#### Scenario: tablero denso
- **WHEN** el primer click cae en un tablero de 4x4 con 15 minas
- **THEN** solo la celda clicada está garantizada libre

### Requirement: Colocación de minas determinista
Las minas MUST generarse con un generador aleatorio sembrado: la misma semilla, mismas dimensiones y mismo primer click MUST producir el mismo tablero.

#### Scenario: misma semilla, mismo tablero
- **WHEN** se juegan dos partidas con la misma semilla y dimensiones y el mismo primer click
- **THEN** las posiciones de las minas son idénticas

### Requirement: Apertura e inundación
Al abrir una celda oculta sin bandera, el juego SHALL revelarla; si la celda no tiene minas vecinas, SHALL revelar recursivamente la región de celdas vacías conectadas junto con sus números frontera.

#### Scenario: inundación desde un cero
- **WHEN** el jugador abre una celda con 0 minas vecinas
- **THEN** se revela toda la región conectada de celdas vacías y sus números frontera

#### Scenario: un solo número
- **WHEN** el jugador abre una celda oculta con 3 minas vecinas
- **THEN** solo se revela esa celda, mostrando el número 3

### Requirement: Banderas
El click derecho sobre una celda oculta SHALL alternar su estado de bandera; una celda con bandera MUST NOT poder abrirse con click izquierdo y el número de banderas SHALL reflejarse en el contador de minas.

#### Scenario: colocar bandera
- **WHEN** el jugador hace click derecho en una celda oculta
- **THEN** la celda muestra bandera y ya no puede abrirse

#### Scenario: quitar bandera
- **WHEN** el jugador hace click derecho en una celda con bandera
- **THEN** la bandera se retira y la celda vuelve a estar oculta

### Requirement: Chording
Un click simple sobre un número revelado cuyo número de banderas vecinas sea igual al número SHALL revelar todas las celdas vecinas sin bandera, incluso si eso produce una derrota.

#### Scenario: chord con banderas correctas
- **WHEN** una celda revelada muestra 2, sus 2 vecinas-mina están bandeadas, y el jugador la pulsa
- **THEN** todas sus vecinas sin bandera se revelan

#### Scenario: chord sin banderas correctas
- **WHEN** el jugador pulsa una celda revelada cuyo número de banderas vecinas no coincide con su número
- **THEN** no se revela ninguna celda

### Requirement: Derrota
Al abrir una mina el juego SHALL terminar en derrota: la mina pulsada SHALL mostrarse explotada, todas las minas MUST quedar reveladas, las banderas colocadas en celdas sin mina SHALL marcarse como erróneas, y el temporizador SHALL detenerse.

#### Scenario: pisar una mina
- **WHEN** el jugador abre una celda que es mina
- **THEN** el estado del juego pasa a derrota, la mina pulsada se muestra explotada, se revelan el resto de minas y el temporizador se detiene

#### Scenario: banderas erróneas
- **WHEN** el juego termina en derrota existiendo banderas en celdas sin mina
- **THEN** esas celdas se marcan con "bandera errónea" (mina tachada con X)

### Requirement: Victoria
El juego SHALL terminar en victoria cuando todas las celdas sin mina estén reveladas: todas las minas MUST bandearse automáticamente y el temporizador SHALL detenerse.

#### Scenario: revelar la última celda
- **WHEN** el jugador revela la última celda que no era mina
- **THEN** el estado del juego pasa a victoria, todas las minas quedan con bandera y el temporizador se detiene

### Requirement: Temporizador
El temporizador SHALL arrancar con el primer click, incrementarse en un segundo por cada segundo transcurrido mientras la partida está activa, y congelarse ante victoria o derrota; su visualización SHALL toparse en 999.

#### Scenario: arranque y parada
- **WHEN** la partida está en curso y el jugador gana tras 42 segundos
- **THEN** el tiempo mostrado es 42 y deja de incrementarse

#### Scenario: tope de visualización
- **WHEN** la partida sigue viva más de 999 segundos
- **THEN** el temporizador muestra 999

### Requirement: Contador de minas
El contador SHALL mostrar `minas − banderas colocadas` y SHALL admitir valores negativos.

#### Scenario: contador negativo
- **WHEN** la partida tiene 10 minas y el jugador ha colocado 12 banderas
- **THEN** el contador muestra -2

### Requirement: Nueva partida
Una partida nueva SHALL reiniciar tablero, minas, banderas, temporizador y contador, y arrancar en el estado "a la espera del primer click" (sin minas colocadas todavía).

#### Scenario: reinicio tras derrota
- **WHEN** el jugador inicia una partida nueva después de una derrota
- **THEN** el tablero queda totalmente oculto, el temporizador muestra 0, el contador muestra el número de minas y no hay minas colocadas
