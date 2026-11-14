//! Compila los recursos de Windows (icono del .exe). En otras
//! plataformas es un no-op.

fn main() {
    #[cfg(windows)]
    {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("assets/icon/smiley.ico");
        resource
            .compile()
            .expect("no se pudieron compilar los recursos de Windows");
    }
    #[cfg(not(windows))]
    {
        // Evita recompilaciones innecesarias al cambiar assets.
        println!("cargo:rerun-if-changed=build.rs");
    }
}
