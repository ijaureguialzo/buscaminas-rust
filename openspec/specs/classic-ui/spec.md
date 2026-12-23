# classic-ui Specification

## Purpose

Define la interfaz gráfica con la piel visual de Windows 95: paleta clásica, biseles 3D, fuente pixel, contadores LED, smiley, menú en ventana en castellano y la entrada por ratón y teclado.

## Requirements

### Requirement: Piel visual de 95
La interfaz SHALL renderizar el look clásico de 1995: fondo plateado #C0C0C0, biseles 3D salientes/hundidos en celdas y controles, celdas de 16 px, los 8 colores clásicos de números, y ventana de tamaño fijo (no redimensionable) ajustado a la dificultad.

#### Scenario: apariencia clásica
- **WHEN** se abre la ventana del juego
- **THEN** el tablero y la cabecera se ven en la paleta de 1995, con biseles 3D y tamaño fijo según la dificultad

### Requirement: Fuente pixel y escalado entero
Los dígitos y textos SHALL usarse con una fuente pixel 7x8, y la interfaz completa SHALL escalar en pasos enteros (1x, 2x, 3x) en pantallas de alta densidad, de modo que el pixel-art nunca quede difuminado.

#### Scenario: pantalla Retina
- **WHEN** la ventana se abre en una pantalla de densidad 2x
- **THEN** la interfaz se dibuja a escala 2x entera, con píxeles nítidos y sin suavizado

### Requirement: Cabecera clásica
La cabecera SHALL mostrar, de izquierda a derecha: el contador de minas como LED rojo de 3 dígitos, el botón del smiley y el temporizador como LED rojo de 3 dígitos.

#### Scenario: cabecera inicial
- **WHEN** la partida acaba de empezar en Intermedio
- **THEN** el contador muestra 040, el temporizador 000 y el smiley muestra la cara neutra

### Requirement: Estados del smiley
El smiley SHALL mostrar 4 estados: neutra (en espera o jugando), sorprendida (mientras el jugador pulsa el ratón sobre el tablero), muerta (tras derrota) y *cool* (tras victoria); un click sobre el smiley SHALL iniciar una nueva partida.

#### Scenario: muerte
- **WHEN** el jugador pierde la partida
- **THEN** el smiley muestra la cara muerta y un click sobre él inicia una nueva partida

#### Scenario: victoria
- **WHEN** el jugador gana la partida
- **THEN** el smiley muestra la cara *cool* (con gafas)

#### Scenario: ratón pulsado
- **WHEN** el jugador tiene el botón del ratón pulsado sobre una celda
- **THEN** el smiley muestra la cara sorprendida y vuelve a la neutra al soltar

### Requirement: Menú clásico en ventana
La ventana SHALL incluir una barra de menú clásica, íntegramente en castellano, con "Juego" (Nueva, Iniciado, Intermedio, Experto, Custom, Salir) y "Ayuda" (Cómo jugar, Acerca de).

#### Scenario: nueva partida desde el menú
- **WHEN** el jugador abre "Juego" y elige "Nueva"
- **THEN** se inicia una partida nueva en la dificultad actual

#### Scenario: cambio de dificultad
- **WHEN** el jugador elige "Experto" en el menú "Juego"
- **THEN** se inicia una partida nueva de 16x30 con 99 minas

### Requirement: Entrada en el tablero
El click izquierdo SHALL abrir celdas ocultas (o ejecutar el chording sobre un número revelado) y el click derecho SHALL alternar la bandera; ambas acciones SOLO MUST ser efectivas mientras la partida está en curso.

#### Scenario: click tras la derrota
- **WHEN** la partida está en derrota y el jugador hace click en una celda
- **THEN** el tablero no cambia

### Requirement: Atajo de teclado N
La tecla "N" SHALL iniciar una nueva partida en la dificultad actual, sin importar el estado de la partida en curso.

#### Scenario: N durante la partida
- **WHEN** el jugador pulsa "N" a mitad de partida
- **THEN** la partida en curso se descarta y empieza una nueva en la misma dificultad

### Requirement: Representación de victoria y derrota
En la derrota, la mina pulsada SHALL mostrarse sobre fondo rojo y el resto de minas SHALL revelarse; en la victoria, todas las minas SHALL mostrarse con bandera; en ambos casos el tablero SHALL seguir viéndose pero sin aceptar jugadas hasta el reinicio.

#### Scenario: mina explotada
- **WHEN** el jugador abre una mina
- **THEN** esa mina se dibuja sobre la celda en rojo y se muestran el resto de minas

### Requirement: Diálogo de dificultad custom
La opción "Custom" SHALL abrir un diálogo para introducir filas, columnas y minas, validando `1 <= minas < filas*columnas` antes de iniciar la partida.

#### Scenario: custom válida
- **WHEN** el jugador introduce 8, 8 y 12 y confirma
- **THEN** se inicia una partida con esos parámetros

#### Scenario: custom inválida
- **WHEN** el jugador introduce 5, 5 y 25 y confirma
- **THEN** el diálogo muestra un error de validación y la partida actual se mantiene

### Requirement: Interfaz en castellano
Todo el texto visible de la interfaz (menús, diálogos, aviso de récord, acerca) SHALL estar en castellano.

#### Scenario: ventana "Acerca de"
- **WHEN** el jugador abre "Ayuda → Acerca de"
- **THEN** el contenido se muestra en castellano
