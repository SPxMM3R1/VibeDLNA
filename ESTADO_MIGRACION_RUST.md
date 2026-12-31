# Estado de la migración de VibeDLNA a Rust + Slint

Actualizado: 2026-12-31 · publicación de la release nativa **v0.1.0**.

**VibeDLNA nativo v0.1.0 está publicado** como aplicación aparte que convive con la app WinForms
1.1.1, bajo **GPL-3.0-only** y **sin firmar**. La migración no está cerrada: faltan la firma
Authenticode real, Windows 10/PC limpio, la validación con TV/SMB reales, el teclado físico y el
lector de pantalla, y una actualización real desde una release nativa posterior. **WinForms 1.1.1
sigue siendo la app operativa** y no se modificó su release.

## Publicación

- **Release:** [VibeDLNA nativo v0.1.0](https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.0)
  (normal, no preliminar), etiqueta `v0.1.0` sobre el commit de publicación.
- **Licencia:** GNU GPL v3 (`GPL-3.0-only`); texto en [`LICENSE`](LICENSE). El ZIP y el instalador
  incluyen `LICENSE`, `LEEME.txt`, `TERCEROS.txt` y los textos OFL; el instalador muestra la
  licencia antes de instalar.
- **Assets:** todos los archivos de `artifacts/rust-release/` (instalador, ZIP, ejecutable,
  `LICENSE`, textos, `.sha256` y `SHA256SUMS.txt`).
- **Firma:** ninguno de los ejecutables está firmado; no hay certificado Authenticode de confianza.
- **Separación de tags:** los tags `v0.*` disparan el workflow nativo y los `v1.*` el de WinForms,
  que ignora `v0.*` para no crear una release de WinForms al publicar la app nativa.

## Qué está implementado y verificado

| Área | Estado |
|---|---|
| Núcleo Rust (`vibedlna-core`) | Biblioteca, IDs del contrato, ajustes e importación WinForms, actividad 1.1.0, registro con rotación. |
| Servidor DLNA/UPnP | HTTP, SSDP, `description.xml`, ContentDirectory, ConnectionManager, medios con Range/HEAD/206/416, miniaturas Windows Shell, metadatos técnicos, auto-rescan robusto. |
| Interfaz Slint | Inicio, Carpetas, Reproductores, Actividad y Opciones; paleta Ctrl+K con los 11 comandos de WinForms; barra de desplazamiento arrastrable; tema del sistema en vivo con `System`; Tab/Mayús+Tab y foco visible; «Copiar dirección»; ACTUALIZACIONES. |
| Tareas de Windows | Instancia única, bandeja con menú, cierre a bandeja, `--minimized`, inicio con Windows (valor propio `VibeDLNA-rs`), mantener despierto, aviso de duplicado. |
| Actualizador | WinHTTP nativo, solo assets nativos, SHA-256/tamaño, ZIP propio seguro, reemplazo con PowerShell oculto y relanzamiento; 8 escenarios de fallo verificados. La app consultó la release publicada v0.1.0 en GitHub y mostró «Actualizaciones: Revisado hoy a las 16:21 · estás al día»; falta probar una actualización real desde una release posterior. |
| Empaquetado | `package-release.ps1`: ZIP portable, `LICENSE`, SHA-256, `SHA256SUMS.txt` (8 entradas), instalador Inno Setup con página de licencia, textos legales/OFL y firma Authenticode opcional. |
| CI | `.github/workflows/rust-windows.yml` (Rust GNU + WinLibs + rustfmt + Inno Setup; sube artefactos, no crea la release) y `build-windows.yml` (WinForms). Ambos pasaron en `main` (runs 53020690636 y 53020690604) y el nativo volvió a pasar en el tag `v0.1.0` (run 53022552915), que no disparó WinForms. |

## Artefactos de la release v0.1.0

En `artifacts/rust-release/` y en la release de GitHub (sin firmar):

| Archivo | Tamaño | SHA-256 |
|---|---:|---|
| `vibedlna.exe` (versión `0.1.0`) | 16 312 320 B | `e69aff5fb0d79043015490de7363c0653da465a60c7e323f5f6569c374221a80` |
| `VibeDLNA-rs-windows.zip` | 8 181 287 B | `8d1d4b9b8bba9ddbd277e7fff45735debe225fa8c4ddda50d3296769c8f70ba4` |
| `VibeDLNA-rs-Setup-0.1.0.exe` | 7 857 050 B | `31350190612cc88522a8ab10721cbc9a5bd3ac46d98173444d5b558d1282d865` |
| `LICENSE` | 35 149 B | `3972dc9744f6499f0f9b2dbf76696f2ae7ad8af9b23dde66d6af86c9dfb36986` |

También se incluyen `LEEME.txt`, `TERCEROS.txt`, `OFL-Chivo.txt`, `OFL-ChivoMono.txt`,
`SHA256SUMS.txt` y los `.sha256` del ZIP y del instalador. El ZIP contiene `vibedlna.exe`,
`LICENSE`, `LEEME.txt`, `TERCEROS.txt` y los dos textos OFL. El instalador instala los mismos
documentos más el ejecutable y el desinstalador. El ejecutable enlaza estáticamente el runtime
GNU, solo usa 30 DLL del sistema (incluida `winhttp.dll`) y no depende de MSVC ni de WinLibs en
tiempo de ejecución.

## Evidencia de verificación

- `cargo fmt --all -- --check` correcto; `cargo test --workspace`: **188 superadas, 0 fallidas,
  4 ignoradas** (104 núcleo + 21 HTTP + 63 app) + 4 pruebas opt-in (SSDP, miniatura Shell, dos de
  metadatos Shell) superadas en rondas anteriores.
- WinForms: `dotnet test` → **118 superadas**; `dotnet build -c Debug` → sin errores ni avisos.
  Prototipo web: `pnpm lint` y `pnpm build` correctos.
- **Instalador**: instalación silenciosa, archivos y hash, alta en Desinstalar, accesos directos,
  ejecución instalada, desinstalación silenciosa y limpieza; página de licencia compilada;
  `LICENSE` instalado con el hash correcto; **reinstalación silenciosa con la app en marcha**
  (la cierra, actualiza y termina en 2,5 s); WinForms y su Run intactos.
- **Portable y actualizador**: ZIP extraído y ejecutado; ZIP real empaquetado servido como
  release v0.2.0 con redirect 302, reemplazo y relanzamiento en offscreen (PID nuevo, HTTP
  activo, cierre limpio); 8 fallos simulados (SHA-256, tamaño, ZIP sin exe, ZIP inválido, HTTP
  500 de API/asset, tag/JSON inválidos) sin relanzar ni modificar el ejecutable.
- **Firma**: flujo opcional probado con certificado autofirmado temporal + sello DigiCert; los
  artefactos publicados quedan sin firmar.
- **Interfaz**: E2E de paleta/teclado, Carpetas/Opciones, ajustes y guardado fallido,
  log/rotación, metadatos, actividad, espera de carpetas, tareas de Windows, arrastre de la
  barra, tema del sistema en vivo y Tab/Mayús+Tab con Espacio/Intro. Capturas: **14** en
  `rust/screenshots/`; en la ronda 17 se regeneraron Inicio (oscuro, claro y vacío) y Opciones
  (oscuro y claro) con los textos de la release.
- **Release v0.1.0**: publicada como release normal, `isLatest=true`; sus 11 assets se descargaron
de GitHub y los SHA-256 coinciden con los locales y con `SHA256SUMS.txt` (8 entradas). El
workflow de Rust pasó en `main` y en el tag `v0.1.0` (run 53022552915) y el de WinForms en `main`
(run 53020690604); el tag nativo no disparó WinForms. La app consultó la release real de GitHub y
registró «Actualizaciones: Revisado hoy a las 16:21 · estás al día»

- **Limpieza final**: `D:\VibeDLNA-QA` eliminado (81 archivos), sin procesos `vibedlna`/`python`
  ni puertos de prueba; claves `VibeDLNA-QA*` eliminadas; `%APPDATA%\VibeDLNA-rs` y
  `%LOCALAPPDATA%\VibeDLNA-rs` ausentes; legado `%APPDATA%\VibeDLNA` con LastWriteTime
  11-12-2026 17:08:39; Run real de WinForms intacto y sin `VibeDLNA-rs`; `AppsUseLightTheme=0`;
  WinForms instalado; 0 certificados `*VibeDLNA*`; sin commit de código pendiente.

## Lo que falta para cerrar la migración

1. **Certificado Authenticode real** y firma en CI (el script ya acepta
   `-SigningCertificateThumbprint`; el workflow aún no firma).
2. **Windows 10/PC limpio**, inicio de sesión real con `--minimized` y una **actualización real**
   desde una release nativa posterior.
3. **TV/VibeDLNA Player real** (descubrimiento, Browse paginado, reproducción, seek,
   reanudación, miniaturas, metadatos, actividad, `UpdateID`) y **SMB/UNC real**.
4. Pruebas manuales: interfaz interactiva del instalador, actualizador lanzando el instalador,
   menú/icono de bandeja, aviso de instancia duplicada, portapapeles real, diálogo nativo de
   carpeta, cambio de nombre tecleado, teclado físico y lector de pantalla, selector `System`
   de tema en la UI, arrastre táctil/clic en la pista y en Actividad/Carpetas.

## Cómo continuar

```powershell
cd rust
.\scripts\cargo.ps1 test --workspace
.\scripts\package-release.ps1
# Con certificado de firma real instalado en CurrentUser\My o LocalMachine\My:
.\scripts\package-release.ps1 -SigningCertificateThumbprint "HUELLA"
```

El detalle por rondas, arquitectura, contrato, riesgos y decisiones está en
[`MIGRACION_RUST.md`](MIGRACION_RUST.md); los comandos y límites por área, en
[`rust/README.md`](rust/README.md); el relevo operativo, en
[`traspaso_vibedlna.md`](traspaso_vibedlna.md).
