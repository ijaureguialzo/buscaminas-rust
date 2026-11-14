//! Todos los strings visibles de la interfaz, en castellano.

/// Nombre de la aplicación (ventana, .app, .deb).
pub const APP_NAME: &str = "Buscaminas";

/// Menú "Juego".
pub const MENU_GAME: &str = "&Juego";
pub const MENU_NEW_GAME: &str = "Nueva\tN";
pub const MENU_BEGINNER: &str = "Iniciado";
pub const MENU_INTERMEDIATE: &str = "Intermedio";
pub const MENU_EXPERT: &str = "Experto";
pub const MENU_CUSTOM: &str = "Custom…";
pub const MENU_EXIT: &str = "Salir";

/// Menú "Ayuda".
pub const MENU_HELP: &str = "&Ayuda";
pub const MENU_MUTE: &str = "Silenciar";
pub const MENU_UNMUTE: &str = "Activar sonido";
pub const MENU_ABOUT: &str = "Acerca de";

/// Diálogo de dificultad custom.
pub const CUSTOM_TITLE: &str = "Dificultad custom";
pub const CUSTOM_ROWS: &str = "Filas";
pub const CUSTOM_COLS: &str = "Columnas";
pub const CUSTOM_MINES: &str = "Minas";
pub const CUSTOM_OK: &str = "Aceptar";
pub const CUSTOM_CANCEL: &str = "Cancelar";
pub const CUSTOM_INVALID: &str =
    "Introduce valores válidos (las minas deben ser menores que filas × columnas)";

/// Diálogo "Acerca de".
pub const ABOUT_TITLE: &str = "Acerca de Buscaminas";
pub const ABOUT_TEXT: &str = "Buscaminas\n\nClon del clásico de 1995,\nescrito en Rust.\n\nEl primer click siempre abre\nuna inundación.\n¡No pisar las minas!";

/// Diálogo "Cómo jugar".
pub const HOWTO_TITLE: &str = "Cómo jugar";
pub const HOWTO_TEXT: &str = "Abre celdas con el click izquierdo.\nMarca minas con el click derecho.\nSi un número tiene todas sus minas\nmarcadas, un click simple lo abre.\n\nN: nueva partida\nSmiley: nueva partida";

/// Diálogo de nuevo récord.
pub const RECORD_TITLE: &str = "¡Nuevo récord!";
pub const RECORD_FORMAT: &str = "{difficulty} — {seconds} s";
