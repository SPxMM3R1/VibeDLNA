# Estado de la migración de VibeDLNA a Rust + Slint

Actualizado: 2026-12-31 · publicación de la release nativa **v0.1.1**.

**VibeDLNA nativo v0.1.1 está publicado** como aplicación aparte que convive con la app
WinForms 1.1.1, bajo **GPL-3.0-only** y **sin firmar**. La 0.1.1 integra la **barra de título
en la cabecera** (sin barra nativa de Windows) y usa el **renderer software** de Slint por
defecto, que evita el OSD `NORMAL` del entorno OpenGL. La migración no está cerrada: faltan la
firma Authenticode real, Windows 10/PC limpio, la validación con TV/SMB reales, el teclado
físico y el lector de pantalla, el doble clic para maximizar y una actualización desde una
release posterior a la 0.1.1. **WinForms 1.1.1 sigue siendo la app operativa**.

## Publicación

- **Última release:** [VibeDLNA nativo v0.1.1](https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.1)
  (normal, no preliminar), publicada el 31-12-2026 a las 22:00:52Z (19:00:52 local), id
  `505875971`, etiqueta anotada `v0.1.1`; la [v0.1.0](https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.0)
  sigue disponible. Tiene 11 assets, descargados y comprobados byte a byte.
- **Licencia:** GNU GPL v3 (`GPL-3.0-only`); texto en [`LICENSE`](LICENSE). El ZIP y el instalador
  incluyen `LICENSE`, `LEEME.txt`, `TERCEROS.txt` y los textos OFL; el instalador muestra la
  licencia antes de instalar.
- **Assets:** los 11 archivos de `artifacts/rust-release/` (instalador, ZIP, ejecutable,
  `LICENSE`, textos, `.sha256` y `SHA256SUMS.txt`), descargados de GitHub con SHA-256 y tamaño
  idénticos a los locales; las 8 entradas de `SHA256SUMS.txt` verificadas.
- **Firma:** ninguno de los ejecutables está firmado; no hay certificado Authenticode de confianza.
- **Separación de tags:** los tags `v0.*` disparan el workflow nativo y los `v1.*` el de WinForms,
  que ignora `v0.*` para no crear una release de WinForms al publicar la app nativa.

## Qué está implementado y verificado

| Área | Estado |
|---|---|
| Núcleo Rust (`vibedlna-core`) | Biblioteca, IDs del contrato, ajustes e importación WinForms, actividad 1.1.0, registro con rotación. |
| Servidor DLNA/UPnP | HTTP, SSDP, `description.xml`, ContentDirectory, ConnectionManager, medios con Range/HEAD/206/416, miniaturas Windows Shell, metadatos técnicos, auto-rescan robusto. |
| Interfaz Slint | Inicio, Carpetas, Reproductores, Actividad y Opciones; **barra de título integrada** en la cabecera con arrastre y botones minimizar/maximizar/restaurar/cerrar; paleta Ctrl+K con los 11 comandos de WinForms; barra de desplazamiento arrastrable; tema del sistema en vivo con `System`; Tab/Mayús+Tab y foco visible; «Copiar dirección»; ACTUALIZACIONES. |
| Ventana y renderer | `no-frame` con cabecera propia de 64 px, `WindowMoveArea`, `resize-border-width` de 6 px salvo maximizada y `WindowButton` con foco/Espacio/Intro. Renderer **software** de Slint por defecto (`BackendSelector`), sin OpenGL ni OSD `NORMAL`; `SLINT_BACKEND` permite forzar otro backend. El doble clic en la cabecera no maximiza. |
| Tareas de Windows | Instancia única, bandeja con menú, cierre a bandeja (también con el botón integrado), `--minimized`, inicio con Windows (valor propio `VibeDLNA-rs`), mantener despierto, aviso de duplicado. |
| Actualizador | WinHTTP nativo, solo assets nativos, SHA-256/tamaño, ZIP propio seguro, reemplazo con PowerShell oculto y relanzamiento; 8 escenarios de fallo verificados. La 0.1.0 detectó la 0.1.1 publicada y se actualizó y relanzó con el ZIP real en una copia aislada. |
| Empaquetado | `package-release.ps1` 0.1.1: ZIP portable, `LICENSE`, SHA-256, `SHA256SUMS.txt` (8 entradas), instalador Inno Setup con página de licencia, textos legales/OFL y firma Authenticode opcional. |
| CI | `.github/workflows/rust-windows.yml` (Rust GNU + WinLibs + rustfmt + Inno Setup) y `build-windows.yml` (WinForms). En `main` (`f4ee2db`): Rust run `53042522675` y WinForms run `53042522667`, ambos en verde. Tag `v0.1.1`: solo Rust, run `53044185169` en verde; WinForms no se disparó. |

## Artefactos de la release v0.1.1

En `artifacts/rust-release/` y en la release de GitHub (sin firmar):

| Archivo | Tamaño | SHA-256 |
|---|---:|---|
| `vibedlna.exe` (versión `0.1.1`) | 16 351 744 B | `4fb8615e74a98ab4da4c02f4b785a27d3f0d376a012a805ec3978f165a4587ed` |
| `VibeDLNA-rs-windows.zip` | 8 196 979 B | `f6972efeed236e25760a13d1899037d83465adb7f26c112dca854d5147d1dd54` |
| `VibeDLNA-rs-Setup-0.1.1.exe` | 7 864 869 B | `cbcd218379c239b16662945e3fa4673d4c5d462b1bcabc5bf97f7e9cb80fa69e` |
| `LICENSE` | 35 149 B | `3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986` |

También se incluyen `LEEME.txt`, `TERCEROS.txt`, `OFL-Chivo.txt`, `OFL-ChivoMono.txt`,
`SHA256SUMS.txt` y los `.sha256` del ZIP y del instalador. El ZIP contiene `vibedlna.exe`,
`LICENSE`, `LEEME.txt`, `TERCEROS.txt` y los dos textos OFL. El ejecutable enlaza estáticamente
el runtime GNU, solo usa 30 DLL del sistema (incluida `winhttp.dll`) y no depende de MSVC ni de
WinLibs en tiempo de ejecución.

## Evidencia de verificación

- `cargo fmt --all -- --check` correcto; `cargo test --workspace`: **188 superadas, 0 fallidas,
  4 ignoradas** (104 núcleo + 21 HTTP + 63 app) + 4 pruebas opt-in (SSDP, miniatura Shell, dos de
  metadatos Shell) superadas en rondas anteriores.
- **Paquete 0.1.1**: compilación completa (pruebas, build release, ZIP e instalador); el ZIP
  release se extrajo y arrancó en offscreen con datos aislados y puerto QA 18210 → HTTP 200,
  versión 0.1.1, renderer software registrado, título `VibeDLNA` y cierre con el botón integrado.
- **Ventana integrada** (`app_r18_window.ps1`, ventana offscreen): clic en tema dentro de la
  barra (`dark`→`light`), minimizar con el botón (`IsIconic=true`), restaurar, y cerrar con el
  botón (la app sale limpiamente). El log registra «Interfaz: renderer software activo (sin
  OpenGL).»; QA usó el puerto 18210 para no chocar con la app instalada en 8210.
- **Capturas**: 14 imágenes actualizadas (13 de la app y el recorte de la barra de 1180 × 64),
  revisadas en oscuro y claro. Las capturas muestran la versión 0.1.1 y el puerto QA 18210.
- **Actualización real 0.1.0 → 0.1.1**: la release 0.1.0 publicada, ejecutada en una copia
  aislada, detectó la 0.1.1 en GitHub, descargó el ZIP real, lo verificó, reemplazó el ejecutable
  y relanzó la 0.1.1 (que registró el renderer software). La ruta del actualizador que lanza
  `VibeDLNA-rs-Setup-*.exe` sigue sin probarse.
- **Instalador**: la página de licencia y el archivo `LICENSE` siguen incluidos; el instalador
  0.1.1 se compiló. No se ejecutó sobre una instalación existente para no alterar la instalación
  real del usuario ni su registro de desinstalación; la lógica del instalador no cambió desde la
  ronda 17 (instalación/desinstalación silenciosa, página de licencia y reinstalación con la app
  en marcha verificadas en las rondas 16–17).
- **Firma**: flujo opcional probado con certificado autofirmado temporal + sello DigiCert; los
  artefactos publicados quedan sin firmar.
- **Release v0.1.1**: 11 assets descargados de GitHub con SHA-256 coincidente con los locales y
  `SHA256SUMS.txt`; workflow nativo en `main` (run `53042522675`) y en el tag `v0.1.1` (run
  `53044185169`), WinForms en `main` (run `53042522667`); el tag no dispara WinForms. La release
  WinForms `v1.1.1` conserva sus 3 assets intactos.

## Lo que falta para cerrar la migración

1. **Certificado Authenticode real** y firma en CI (el script ya acepta
   `-SigningCertificateThumbprint`; el workflow aún no firma).
2. **Windows 10/PC limpio**, inicio de sesión real con `--minimized` y una **actualización real**
   desde una release nativa posterior a la 0.1.1.
3. **TV/VibeDLNA Player real** (descubrimiento, Browse paginado, reproducción, seek,
   reanudación, miniaturas, metadatos, actividad, `UpdateID`) y **SMB/UNC real**.
4. Pruebas manuales: **doble clic en la barra de título** (no implementado), arrastre y
   redimensionado con ratón físico, interfaz interactiva del instalador, actualizador lanzando
   el instalador, menú/icono de bandeja, aviso de instancia duplicada, portapapeles real,
   diálogo nativo de carpeta, cambio de nombre tecleado, teclado físico y lector de pantalla,
   selector `System` de tema en la UI, arrastre táctil/clic en la pista y en Actividad/Carpetas.

## Cómo continuar

```powershell
cd rust
.\scripts\cargo.ps1 test --workspace
.\scripts\package-release.ps1
# Con certificado de firma real instalado en CurrentUser\My o LocalMachine\My:
.\scripts\package-release.ps1 -SigningCertificateThumbprint "HUELLA"
```

## Limpieza y estado final (verificado)

- Se eliminaron `D:\VibeDLNA-QA` (95 archivos, 191,1 MB), `%TEMP%\vibedlna-release-v0.1.1`
  (11 archivos descargados), `%TEMP%\VibeDLNA-rs-Update`, `%TEMP%\vibedlna-qa` y la clave
  `HKCU\Software\VibeDLNA-QA-Tests`. No queda ningún proceso de prueba ni puerto de prueba
  ocupado (`18210` y `8211` libres).
- La app real del usuario sigue en marcha (PID 25472) y sigue siendo la 0.1.0
  (`e69aff5f…221a80`): no se tocó ni su instalación ni su release. Se conservaron sus datos
  reales `%APPDATA%\VibeDLNA-rs` y `%LOCALAPPDATA%\VibeDLNA-rs`; el legado
  `%APPDATA%\VibeDLNA` mantiene LastWriteTime 11-12-2026 17:08:39.
- El valor Run `VibeDLNA` de WinForms sigue intacto y no se añadió `VibeDLNA-rs`;
  `AppsUseLightTheme=0`; no hay certificados `*VibeDLNA*`. Los scripts y logs de QA de la
  ronda 18 se conservan en `%TEMP%\vibedlna-rust-qa` como evidencia.

Detalle por rondas, arquitectura, contrato, riesgos y decisiones en
[`MIGRACION_RUST.md`](MIGRACION_RUST.md); comandos y límites por área, en
[`rust/README.md`](rust/README.md); relevo operativo, en
[`traspaso_vibedlna.md`](traspaso_vibedlna.md).
