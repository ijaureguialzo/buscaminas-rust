//! Empaquetador de Buscaminas: produce los artefactos distribuibles
//! (.app / .exe + zip / .deb) a partir del binario ya compilado, usando
//! `tauri-bundler` sin necesidad de un proyecto Tauri.
//!
//! Uso:
//!   buscaminas-bundler --out <dir-target-release> --bin <nombre-binario>
//!                      --version <semver> [--icon <ruta>]...
//!                      [--homepage <url>] [--author <nombre>]...
//!
//! Los iconos se reciben como rutas absolutas (el bundler las resuelve
//! relativas al directorio de trabajo).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
#[cfg(target_os = "linux")]
use tauri_bundler::bundle::DebianSettings;
#[cfg(target_os = "macos")]
use tauri_bundler::bundle::MacOsSettings;
use tauri_bundler::bundle::{
    AppCategory, BundleBinary, BundleSettings, PackageSettings, PackageType, SettingsBuilder,
    bundle_project,
};

const PRODUCT: &str = "Buscaminas";
const DESCRIPTION: &str = "Buscaminas clásico con el aspecto de Windows 95.";
const LICENSE: &str = "Apache-2.0";
const HOMEPAGE: &str = "https://github.com/widemos/buscaminas-rust";

struct Args {
    out: PathBuf,
    bin: String,
    version: String,
    icons: Vec<String>,
    homepage: Option<String>,
    authors: Vec<String>,
    /// Fuerza el zip portable aunque no estemos en Windows (pruebas).
    zip: bool,
}

fn main() -> Result<()> {
    env_logger::init();
    let args = parse_args()?;
    let triple = host_triple()?;

    // El binario debe estar ya compilado en <out>/<bin>(.exe).
    let bin_path = if cfg!(windows) {
        args.out.join(format!("{}.exe", args.bin))
    } else {
        args.out.join(&args.bin)
    };
    if !bin_path.exists() {
        bail!(
            "no encuentro el binario en {} (ejecuta `cargo build --release` antes)",
            bin_path.display()
        );
    }

    let bundle_settings = BundleSettings {
        identifier: Some("io.github.widemos.buscaminas".into()),
        publisher: Some(args.authors.first().cloned().unwrap_or_default()),
        homepage: args.homepage.clone().or_else(|| Some(HOMEPAGE.into())),
        icon: Some(args.icons.clone()),
        copyright: Some(format!("© 2026 {}", args.authors.join(", "))),
        license: Some(LICENSE.into()),
        category: Some(AppCategory::Game),
        short_description: Some(DESCRIPTION.into()),
        long_description: Some(
            "Clon multiplataforma de Buscaminas con la estética de Windows 95 \
             y las reglas cómodas de Windows 10: dificultad custom, temporizador, \
             récords locales, sonido 8-bit y menú en castellano."
                .into(),
        ),
        #[cfg(target_os = "macos")]
        macos: MacOsSettings {
            bundle_version: Some(args.version.clone()),
            ..Default::default()
        },
        #[cfg(target_os = "linux")]
        deb: DebianSettings {
            section: Some("games".into()),
            priority: Some("optional".into()),
            ..Default::default()
        },
        ..BundleSettings::default()
    };

    let package_types = if cfg!(target_os = "macos") {
        vec![PackageType::MacOsBundle]
    } else if cfg!(target_os = "linux") {
        vec![PackageType::Deb]
    } else {
        // Windows: portable .exe + zip (sin instalador) → zip manual.
        Vec::new()
    };

    let settings = SettingsBuilder::new()
        .project_out_directory(&args.out)
        .package_types(package_types)
        .package_settings(PackageSettings {
            product_name: PRODUCT.into(),
            version: args.version.clone(),
            description: DESCRIPTION.into(),
            homepage: args.homepage.clone().or_else(|| Some(HOMEPAGE.into())),
            authors: Some(args.authors.clone()),
            default_run: None,
        })
        .bundle_settings(bundle_settings)
        .binaries(vec![BundleBinary::new(args.bin.clone(), true)])
        .target(triple.clone())
        .no_sign(true)
        .binary_patching(false)
        .build()
        .context("configuración del bundler")?;

    let bundles = bundle_project(&settings)?;

    let mut outputs: Vec<PathBuf> = Vec::new();
    for b in &bundles {
        for p in &b.bundle_paths {
            println!("artefacto: {}", p.display());
            outputs.push(p.clone());
        }
    }

    // macOS: firma ad-hoc (funciona sin certificado, la app es local).
    #[cfg(target_os = "macos")]
    for path in &outputs {
        if path.extension().and_then(|e| e.to_str()) == Some("app") {
            let status = std::process::Command::new("codesign")
                .args([
                    "--force",
                    "--deep",
                    "--options",
                    "runtime",
                    "--sign",
                    "-",
                    path.to_str().unwrap_or_default(),
                ])
                .status()
                .context("codesign")?;
            if !status.success() {
                bail!("codesign ad-hoc falló para {}", path.display());
            }
            println!("firmado ad-hoc: {}", path.display());
        }
    }

    // Windows: zip portable (exe + icono + LEEME) sin instalador.
    if cfg!(windows) || args.zip {
        let zip_dir = args.out.join("bundle");
        fs::create_dir_all(&zip_dir)?;
        let zip_path = zip_dir.join(format!("Buscaminas-{}-windows-x86_64.zip", args.version));
        make_zip(&zip_path, &bin_path, &args)?;
        println!("artefacto: {}", zip_path.display());
        outputs.push(zip_path);
    }

    if outputs.is_empty() {
        println!("(no se ha producido ningún artefacto)");
    }
    Ok(())
}

/// Zip portable de Windows: carpeta con el .exe, el icono y un LEEME.
fn make_zip(zip_path: &Path, bin_path: &Path, args: &Args) -> Result<()> {
    let file = fs::File::create(zip_path)
        .with_context(|| format!("no se pudo crear {}", zip_path.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let exe_name = bin_path.file_name().unwrap().to_str().unwrap().to_string();
    zip.start_file(format!("Buscaminas/{exe_name}"), options)?;
    zip.write_all(&fs::read(bin_path)?)?;

    if let Some(icon) = args
        .icons
        .iter()
        .find(|i| i.ends_with(".ico"))
        .or_else(|| args.icons.first())
    {
        let icon_src = Path::new(icon);
        if icon_src.exists() {
            let dest = format!(
                "Buscaminas/{}",
                icon_src.file_name().unwrap().to_str().unwrap()
            );
            zip.start_file(dest.clone(), options)?;
            zip.write_all(&fs::read(icon_src)?)?;
        }
    }

    zip.start_file("Buscaminas/LEEME.txt", options)?;
    zip.write_all(
        format!(
            "{PRODUCT} v{}\n\nDoble clic en {} para jugar. Sin instalación.\n\nLicencia: {}\n{}",
            args.version, exe_name, LICENSE, HOMEPAGE
        )
        .as_bytes(),
    )?;

    zip.finish()?;
    Ok(())
}

/// Triple del host (el bundler solo empaqueta para la plataforma donde corre).
fn host_triple() -> Result<String> {
    let arch = std::env::consts::ARCH;
    let os = std::env::consts::OS;
    let triple = match os {
        "macos" => format!("{arch}-apple-darwin"),
        "linux" => format!("{arch}-unknown-linux-gnu"),
        "windows" => format!("{arch}-pc-windows-msvc"),
        _ => bail!("sistema operativo no soportado: {os}"),
    };
    Ok(triple)
}

fn parse_args() -> Result<Args> {
    let mut out = None;
    let mut bin = None;
    let mut version = None;
    let mut homepage = None;
    let mut icons = Vec::new();
    let mut authors = Vec::new();
    let mut zip = false;

    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--out" => out = Some(PathBuf::from(it.next().context("--out necesita un valor")?)),
            "--bin" => bin = Some(it.next().context("--bin necesita un valor")?),
            "--version" => version = Some(it.next().context("--version necesita un valor")?),
            "--homepage" => homepage = Some(it.next().context("--homepage necesita un valor")?),
            "--icon" => icons.push(it.next().context("--icon necesita una ruta")?),
            "--author" => authors.push(it.next().context("--author necesita un valor")?),
            "--zip" => zip = true,
            other => bail!("argumento desconocido: {other}"),
        }
    }

    Ok(Args {
        out: out.context("falta --out <dir-release>")?,
        bin: bin.context("falta --bin <nombre>")?,
        version: version.context("falta --version <semver>")?,
        homepage,
        icons,
        authors: if authors.is_empty() {
            vec!["widemos <widemos@users.noreply.github.com>".into()]
        } else {
            authors
        },
        zip,
    })
}
