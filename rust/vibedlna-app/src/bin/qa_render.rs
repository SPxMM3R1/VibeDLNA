//! Renderizador sin ventana para capturas de QA de la interfaz real.
//!
//! Usa el backend de pruebas de Slint con su rasterizador software, de modo que
//! las capturas no abren ventanas, no dependen del escritorio y no incluyen
//! superposiciones del driver gráfico. Solo se compila con `--features qa`.

#[allow(dead_code)]
#[path = "../view_model.rs"]
mod view_model;

slint::include_modules!();

use slint::{ComponentHandle, ModelRc, VecModel};
use std::error::Error;
use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use vibedlna_core::library::{LibraryScan, ShareOptions, scan_library};
use view_model::{FolderRowData, summary_for_scan};

const HELP: &str = "\
qa_render - captura sin ventana de la interfaz Slint (QA)

USO:
  qa_render --out <archivo.png> [--media <carpeta>]... [--theme dark|light]
            [--device <nombre>] [--note <texto>] [--width <px>] [--height <px>]

Sin --media se renderiza el estado vacío. No lee ni escribe la configuración real.
";

struct Args {
    out: PathBuf,
    media: Vec<PathBuf>,
    theme: String,
    device: String,
    note: Option<String>,
    width: u32,
    height: u32,
}

fn parse_args() -> Result<Args, String> {
    let mut out: Option<PathBuf> = None;
    let mut media = Vec::new();
    let mut theme = "dark".to_string();
    let mut device = "VibeDLNA - QA".to_string();
    let mut note = None;
    let mut width: u32 = 1180;
    let mut height: u32 = 690;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = Some(PathBuf::from(args.next().ok_or("--out necesita una ruta")?)),
            "--media" => media.push(PathBuf::from(
                args.next().ok_or("--media necesita una ruta")?,
            )),
            "--theme" => {
                theme = args.next().ok_or("--theme necesita dark o light")?;
                if theme != "dark" && theme != "light" {
                    return Err("--theme solo admite dark o light".into());
                }
            }
            "--device" => device = args.next().ok_or("--device necesita un nombre")?,
            "--note" => note = Some(args.next().ok_or("--note necesita un texto")?),
            "--width" => {
                width = args
                    .next()
                    .ok_or("--width necesita un número")?
                    .parse()
                    .map_err(|_| "--width debe ser un entero positivo")?;
            }
            "--height" => {
                height = args
                    .next()
                    .ok_or("--height necesita un número")?
                    .parse()
                    .map_err(|_| "--height debe ser un entero positivo")?;
            }
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            other => return Err(format!("Argumento no reconocido: {other}")),
        }
    }
    let out = out.ok_or("Falta --out <archivo.png>")?;
    Ok(Args {
        out,
        media,
        theme,
        device,
        note,
        width,
        height,
    })
}

fn count_to_int(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

fn rows_model(rows: Vec<FolderRowData>) -> ModelRc<FolderRow> {
    let ui_rows: Vec<FolderRow> = rows
        .into_iter()
        .map(|row| FolderRow {
            title: row.title.into(),
            detail: row.detail.into(),
            summary: row.summary.into(),
            status: row.status.into(),
            available: row.available,
        })
        .collect();
    ModelRc::new(VecModel::from(ui_rows))
}

/// Debe reflejar `apply_scan` de `main.rs`: si cambia el mapeo de estado, se
/// actualizan los dos.
fn apply_scan(ui: &AppWindow, scan: &LibraryScan) {
    let view = summary_for_scan(scan);
    let app = ui.global::<AppData>();
    app.set_hero_title(view.hero_title.into());
    app.set_hero_detail(view.hero_detail.into());
    app.set_bay_note(view.bay_note.into());
    app.set_library_note(view.library_note.into());
    app.set_shared_folders(count_to_int(scan.shared_folder_count()));
    app.set_videos(count_to_int(scan.totals.videos));
    app.set_audio(count_to_int(scan.totals.audio));
    app.set_images(count_to_int(scan.totals.images));
    app.set_folder_rows(rows_model(view.rows));
    app.set_scanning(false);
}

fn write_png(
    path: &Path,
    buffer: &slint::SharedPixelBuffer<slint::Rgba8Pixel>,
) -> Result<(), Box<dyn Error>> {
    let file = File::create(path)?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), buffer.width(), buffer.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(buffer.as_bytes())?;
    writer.finish()?;
    Ok(())
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = parse_args().map_err(|message| format!("{message}\n\n{HELP}"))?;

    slint::platform::set_platform(Box::new(i_slint_backend_testing::TestingBackend::new(
        i_slint_backend_testing::TestingBackendOptions {
            mock_time: false,
            threading: false,
            renderer_name: Some("software".into()),
        },
    )))
    .map_err(|error| error.to_string())?;

    let ui = AppWindow::new()?;
    let dark = args.theme != "light";
    ui.global::<Theme>().set_dark(dark);
    ui.global::<AppData>()
        .set_device_name(args.device.clone().into());
    ui.global::<AppData>()
        .set_version(env!("CARGO_PKG_VERSION").into());
    let note = args.note.clone().unwrap_or_else(|| {
        if args.media.is_empty() {
            "DATOS · QA visual sin datos reales · sin carpetas".to_string()
        } else {
            "DATOS · QA visual sin datos reales · --media (solo esta sesión)".to_string()
        }
    });
    ui.global::<AppData>().set_data_note(note.into());

    let scan = scan_library(&args.media, ShareOptions::default());
    apply_scan(&ui, &scan);

    ui.show()?;
    ui.window().set_size(slint::LogicalSize::new(
        args.width as f32,
        args.height as f32,
    ));
    let snapshot = ui.window().take_snapshot()?;
    if let Some(parent) = args.out.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    write_png(&args.out, &snapshot)?;
    println!(
        "{} ({}x{})",
        args.out.display(),
        snapshot.width(),
        snapshot.height()
    );
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("qa_render: {error}");
        std::process::exit(1);
    }
}
