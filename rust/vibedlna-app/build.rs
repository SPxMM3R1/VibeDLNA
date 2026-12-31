fn main() {
    println!("cargo:rerun-if-changed=ui");
    println!("cargo:rerun-if-changed=fonts");
    println!("cargo:rerun-if-changed=assets");
    slint_build::compile("ui/app.slint").expect("no se pudo compilar la interfaz Slint");
    compile_windows_icon();
}

/// Incrusta el icono «Emisora» y los datos de versión en el ejecutable. El
/// recurso se genera a partir de `CARGO_PKG_VERSION` para que la versión del
/// `.exe` no se separe de la de `Cargo.toml`. Usa `windres` de WinLibs (el
/// wrapper `scripts/cargo.ps1` lo pone en el PATH). Si no está disponible,
/// avisa y deja compilar la app con el icono por defecto.
fn compile_windows_icon() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=assets/app.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = std::path::PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR no está definido"),
    );
    let icon_path = manifest_dir.join("assets").join("app.ico");
    let out_dir =
        std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR no está definido"));
    let version = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION no está definido");
    let (major, minor, patch, build) = numeric_version(&version);
    let resource_script = out_dir.join("vibedlna-resource.rc");
    let icon_rc = icon_path.to_string_lossy().replace('\\', "/");
    let resource_content = format!(
        r#"1 ICON "{icon_rc}"

1 VERSIONINFO
FILEVERSION {major},{minor},{patch},{build}
PRODUCTVERSION {major},{minor},{patch},{build}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040a04b0"
        BEGIN
            VALUE "CompanyName", "VibeDLNA"
            VALUE "FileDescription", "VibeDLNA nativo (Rust + Slint)"
            VALUE "FileVersion", "{version}"
            VALUE "InternalName", "vibedlna"
            VALUE "OriginalFilename", "vibedlna.exe"
            VALUE "ProductName", "VibeDLNA"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x40a, 1200
    END
END
"#
    );
    if let Err(error) = std::fs::write(&resource_script, resource_content) {
        println!(
            "cargo:warning=no se pudo generar el recurso de versión ({error}); el ejecutable usará el icono por defecto"
        );
        return;
    }
    let resource_object = out_dir.join("vibedlna-resource.o");
    let result = std::process::Command::new("windres")
        .arg("--input")
        .arg(&resource_script)
        .arg("--output")
        .arg(&resource_object)
        .args(["--output-format=coff"])
        .status();

    match result {
        Ok(status) if status.success() => {
            println!("cargo:rustc-link-arg={}", resource_object.display());
        }
        Ok(status) => {
            println!(
                "cargo:warning=windres terminó con código {status}; el ejecutable usará el icono por defecto"
            );
        }
        Err(error) => {
            println!(
                "cargo:warning=no se pudo ejecutar windres ({error}); el ejecutable usará el icono por defecto. Usa scripts\\cargo.ps1 para compilar con WinLibs"
            );
        }
    }
}

/// `0.1.0` → `(0, 1, 0, 0)`; ignora prelanzamientos (`-rc.1`) y metadatos
/// (`+build`). Los componentes no numéricos quedan en 0 para no romper la
/// compilación por un recurso informativo.
fn numeric_version(version: &str) -> (u64, u64, u64, u64) {
    let core = version.split(['-', '+']).next().unwrap_or(version);
    let mut parts = core.split('.').map(|part| part.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}
