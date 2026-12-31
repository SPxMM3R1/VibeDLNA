# VibeDLNA nativo (Rust + Slint) · fases 1–5

Esta carpeta contiene la reescritura nativa de VibeDLNA. **La app WinForms de la raíz
sigue siendo la operativa.** La fase 1 dejó el núcleo de biblioteca y el shell Slint; la
fase 2, en curso, tiene el **servidor DLNA/UPnP en `vibedlna-core`** (HTTP, SSDP,
ContentDirectory, ConnectionManager, medios con Range, **miniaturas Windows Shell con
calentamiento**, **metadatos técnicos**, **actividad de reproducción 1.1.0** y
**auto-rescan**) **conectado a la ventana**:
arranca con la app si hay carpetas, muestra la dirección real y se puede iniciar, detener,
reescanear y reaccionar a cambios en disco. La actividad ya se registra, persiste, se muestra
en las pantallas **Reproductores** y **Actividad** y se escribe en `VibeDLNA.log`; la ventana
tiene navegación entre **Inicio**, **Carpetas**, **Reproductores**, **Actividad** y
**Opciones**, y las dos últimas permiten gestionar de verdad carpetas, tipos compartidos,
auto-rescan, autoarranque y nombre con persistencia en `settings.json`. La interfaz incluye
una **paleta de comandos (Ctrl+K)** con los 11 comandos de WinForms y navegación con flechas
entre pestañas y filtros. También tiene instancia única, bandeja del sistema, cierre a bandeja,
`--minimized`, inicio con Windows, mantener despierto mientras alguien ve algo y **actualizador
de GitHub**; Opciones incluye la sección ACTUALIZACIONES y la paleta «Copiar dirección». La
fase 5 ya genera ZIP portable, hashes e instalador Inno Setup y tiene workflow de CI de Rust.
La **release v0.1.1 está publicada** (GPL-3.0-only, sin firmar) como app aparte:
[descargar](https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.1). La 0.1.1 integra la barra
de título en la cabecera y usa el renderer software por defecto (sin el OSD `NORMAL` del
entorno OpenGL); la actualización real desde la 0.1.0 se verificó con el actualizador de GitHub.
El instalador y el ZIP se probaron en local, incluida la reinstalación silenciosa con la app en
marcha; faltan la validación con el reproductor Android/TV, la prueba de SMB real, Windows
10/PC limpio, la interfaz interactiva del instalador y la firma Authenticode. El plan, las
decisiones y el
contrato que se conserva están en [`../MIGRACION_RUST.md`](../MIGRACION_RUST.md); el resumen de
estado y pendientes, en [`../ESTADO_MIGRACION_RUST.md`](../ESTADO_MIGRACION_RUST.md).

## Qué hace ya

- **Ventana y renderer**: la ventana no tiene marco nativo; la cabecera es la barra de título
  integrada (`WindowMoveArea` para arrastrar y controles minimizar, maximizar/restaurar y cerrar,
  con foco y Espacio/Intro). El renderer por defecto es el **software** de Slint
  (`BackendSelector`), que evita el OSD `NORMAL` de las ventanas OpenGL; `SLINT_BACKEND` puede
  forzar otro backend. El doble clic en la cabecera no maximiza (se usa el botón).
- Carga su propia configuración en `%APPDATA%\VibeDLNA-rs\settings.json`. En el primer
  arranque **importa una sola vez** la configuración de WinForms (UUID, puerto, carpetas,
  nombre de dispositivo, tipos compartidos, tema y opciones) sin modificar el archivo
  original.
- Escanea de verdad las carpetas configuradas (solo listados y metadatos; no abre medios),
  cuenta videos, audios e imágenes, suma tamaños, marca carpetas ausentes/sin permiso y
  omite enlaces y puntos de unión.
- Calcula los IDs estables del contrato (`R:`, `D:`, `F:`) y los vectores de prueba coinciden
  con el contrato del reproductor Android.
- Muestra el shell nativo Slint con la marca **Emisora**, tipografías **Chivo**, la dirección
  **«Bahía de señal»** y tema claro/oscuro. El botón **Reescanear** lanza un escaneo en
  segundo plano y actualiza la interfaz.
- Incrusta el icono «Emisora» y la versión en el ejecutable; la ventana usa el mismo icono.
- **Servidor DLNA/UPnP en el núcleo** (`catalog.rs`, `dlna_xml.rs`, `http.rs`, `ssdp.rs`,
  `dlna_server.rs`, `watcher.rs`, `media_description.rs`, `windows_media.rs`):
  `description.xml`, los dos SCPD, `Browse`/`GetSystemUpdateID`/
  `GetSearchCapabilities`/`GetSortCapabilities`, ConnectionManager, `/media/...` con
  Range/HEAD/206/416, landing, `OPTIONS`, `SUBSCRIBE`, SSDP alive/byebye/M-SEARCH, fallback de
  puerto, `rescan()` con `UpdateID` y conteo de videos. Lo cubren 104 pruebas unitarias de
  núcleo y 21 de integración HTTP; además hay cuatro pruebas reales opt-in (una de humo SSDP,
  una de miniatura Shell y dos de metadatos Shell).
- **Miniaturas y calentamiento** (`thumbnail.rs`, `warmup.rs`, `windows_thumbnail.rs`):
  al arrancar o tras un rescan se preparan en segundo plano (máx. 2 operaciones) miniaturas
  JPEG 320×180 de los medios compartidos con Windows Shell (`IShellItemImageFactory` a
  640×360, recorte centrado 16:9, calidad 86). La caché es por SHA-256 del contenido
  (`<hash>.jpg`) con índice `index.json` por ruta, longitud y mtime, escritura atómica y
  dedupe; el DIDL anuncia `upnp:albumArtURI` solo cuando el JPG está listo y
  `/thumbnail/<hash>.jpg` lo sirve con `Cache-Control` inmutable. Browse y HTTP nunca hashean,
  abren ni generan el medio. La caché vive en
  `%LOCALAPPDATA%\VibeDLNA-rs\ThumbnailCache` (o `-dev`; con `--data-dir`, en
  `<data-dir>\ThumbnailCache`) y no se comparte con WinForms.
- **Metadatos técnicos** (`media_description.rs`, `windows_media.rs`, dentro de
  `thumbnail.rs`): en el mismo calentamiento y antes de generar el JPG se leen del Shell la
  duración (`System.Media.Duration`, ticks de 100 ns), resolución, bitrate total, canales y
  códecs (FourCC/compresión de vídeo y formato de audio); se guardan en `index.json`
  (`DurationTicks`, `Technical`) y se publican en el DIDL como `res@duration`
  (`H:MM:SS.mmm`), `res@resolution`, `res@bitrate` (bytes/s), `res@nrAudioChannels` y
  `dc:description` («H.264 · AAC 1.0», «HEVC · E-AC3 5.1»…). Las imágenes no consultan el
  Shell ni llevan atributos técnicos. Cada dato ausente se omite; Browse y HTTP nunca miden.
- **Auto-rescan robusto**: si `autoScan` está activo (por defecto sí, importado de WinForms),
  se vigilan **todas** las carpetas configuradas, existan o no. Las locales usan
  `FindFirstChangeNotificationW` (recursivo) con 150 ms de calma; las de red (UNC o unidad
  asignada a un recurso remoto) y las que no admiten notificación se sondean cada 10 s
  (rutas, tamaños y mtimes; nunca abre archivos). Si una raíz aparece o desaparece, se avisa
  para rescanear y la vigilancia se rearma al volver; si el aviso cae dentro del throttle de
  500 ms se reintenta hasta 1 s. El vigilante se arma antes del escaneo inicial para no
  perder cambios durante el arranque. Con `autoScan: false` no se crean watchers ni hay
  `UpdateID` automáticos. El interruptor «Detectar cambios solo» está en Carpetas y recrea
  el vigilante y el servidor al cambiarlo. Con el interruptor apagado, un archivo nuevo se
  ve al navegar porque el catálogo enumera las carpetas en vivo (igual que WinForms); lo que
  no ocurre es el reescaneo, el cambio de `UpdateID` ni el recálculo del recuento.
- **Espera de carpetas**: si `autoStartServer` está activo y ninguna carpeta configurada
  existe todavía (disco USB o recurso de red que se monta después), la app no arranca el
  servidor y comprueba cada segundo; en cuanto aparece alguna, arranca el servidor y publica
  su contenido. Detener el servidor a mano cancela la espera.
- **Actividad de reproducción (1.1.0)**: identifica al cliente por `User-Agent` e IP
  (VibeDLNA Player, VLC, Kodi o «Desconocido» por IP); deduce «viendo ahora» (GET de vídeo en
  los últimos 15 s), «seguir viendo» (solo el Player, por id y archivo; 7 días, ≤95 %, máximo
  50) y reproductores vistos (30 días) a partir de los rangos HTTP. Persiste
  `seguir-viendo.json` y `reproductores.json` en la carpeta de datos nativa (mismo esquema
  PascalCase que WinForms, fechas UTC ISO `Z`; nunca en `%APPDATA%\VibeDLNA`) y emite las
  frases de carpeta abierta, reproducción (con calidad si la caché la conoce) y 416.
- **Actividad visible y registro**: barra de navegación con **Inicio**, **Carpetas**,
  **Reproductores**, **Actividad** y **Opciones**. Reproductores muestra «Vistos en la red» y «Seguir viendo» (en vivo cada 2 s
  o desde los JSON guardados si el servidor está detenido). Actividad muestra el registro de
  la sesión (máx. 500, más reciente primero) con píldoras Todo/Reproducción/Navegación/
  Servidor/Errores, búsqueda por texto y horas locales. Todos los mensajes del servidor y los
  propios de la app se escriben en `VibeDLNA.log` (`yyyy-MM-dd HH:mm:ss  mensaje`, hora
  local, rotación a `VibeDLNA.previous.log` al llegar a 1 MiB). La sesión no lee el log
  antiguo. Capturas en `rust/screenshots/`.
- **Carpetas y Opciones (ronda 8)**: Carpetas lista cada carpeta con el estado de su último
  escaneo (ruta, conteos/tamaño, chip `LISTA`/`PARCIAL`/`SIN ESCANEAR`/`SIN ACCESO`/
  `NO DISPONIBLE`), permite añadir con el diálogo nativo del Shell (`IFileOpenDialog` con
  `FOS_PICKFOLDERS`), quitar (sin distinguir mayúsculas al comparar), activar o desactivar
  Video/Música/Imágenes y encender o apagar «Detectar cambios solo». No deja apagar los tres
  tipos a la vez. Si `--media` está activo, una nota avisa de que sustituye a las carpetas
  guardadas durante la sesión. Opciones permite cambiar «Nombre en la TV» (vacío no se
  acepta; igual al actual no cambia nada), muestra la dirección real y la carpeta de datos y
  tiene el interruptor «Compartir al abrir la app». Los cambios se guardan siempre; los que
  el servidor lee al arrancar (carpetas, tipos, auto-rescan, nombre) lo recrean si está
  activo, mientras que el autoarranque solo se guarda. Si guardar falla, se revierte el
  estado en memoria, se conserva el archivo anterior y se avisa en la pantalla y en el log.
- **Paleta de comandos y teclado (rondas 9–11)**: botón «Buscar o ejecutar · Ctrl K» en la
  barra de navegación y atajo global **Ctrl+K**; la paleta modal ocupa la ventana, centra una
  tarjeta de 640 px y ofrece un buscador con foco automático y **11 comandos** (las cinco
  secciones, Iniciar/Detener servidor, Reescanear biblioteca, Copiar dirección, Añadir carpeta,
  Cambiar a tema claro/oscuro y Buscar actualizaciones). El alto de la tarjeta se calcula con
  el contenido, de modo que las 11 filas caben y quedan centradas a 690 px. La búsqueda ignora
  mayúsculas y acentos latinos, ordena por título, palabras clave y grupo, y se maneja con
  flechas, PageUp/PageDown, Intro y Esc; clic en una fila ejecuta el comando y clic fuera
  cierra. Al cerrar, el foco vuelve a la pestaña activa. Las pestañas se recorren con
  Izquierda/Derecha/Inicio/Fin y las píldoras de Actividad también; el buscador de Actividad
  conserva sus flechas de cursor. Las filas de Actividad se alinean arriba y no se estiran
  cuando hay pocas. Capturas: `fase-3-paleta-{oscuro,claro}.png`.
- **Tareas de Windows (ronda 10)**: instancia única por carpeta de datos (mutex
  `Local\VibeDLNA-rs-<hash>`; la segunda instancia sale con código 0 y, fuera de QA, desarrollo
  o `--minimized`, muestra un aviso). Bandeja nativa con Slint `SystemTrayIcon`: icono Emisora,
  tooltip «VibeDLNA · compartiendo/detenido», clic izquierdo para mostrar y menú Mostrar /
  Iniciar-Detener servidor / Salir. «Cerrar la ventana la deja en la bandeja» oculta la
  ventana manteniendo servidor y proceso; desactivado, cerrar termina la app. `--minimized`
  arranca oculta si la bandeja y los ajustes lo permiten. «Abrir con Windows» escribe el valor
  propio `VibeDLNA-rs` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` con
  `"<exe>" --minimized` (no toca el valor `VibeDLNA` de WinForms); el registro manda al
  arrancar y la UI revierte si falla. «Evitar que el PC se suspenda mientras alguien ve algo»
  usa `SetThreadExecutionState` solo mientras hay alguien en «Viendo ahora» y el ajuste está
  activo; al terminar vuelve a `ES_CONTINUOUS`. Todo se refleja en la tarjeta WINDOWS de
  Opciones.
- **Actualizador y portapapeles (ronda 11)**: Opciones tiene la sección **ACTUALIZACIONES**
  con la versión, el estado («Sin revisar todavía.», «Comprobando…», «Revisado hoy a las
  HH:mm · …») y un botón «Buscar ahora» que pasa a «Actualizar» cuando hay versión nueva. La
  primera vez que se entra en Opciones se consulta la última release de GitHub con WinHTTP
  nativo (HTTPS y redirecciones, sin crates HTTP/TLS). Solo se aceptan assets nativos
  (`VibeDLNA-rs-windows.zip`, `VibeDLNA-rs-Setup-*.exe` o `vibedlna.exe`); las releases
  actuales de WinForms se muestran como «no contiene un paquete compatible» y no se instalan.
  Al actualizar se descarga, verifica tamaño y SHA-256, extrae el ZIP (deflate/almacenado, CRC
  y rutas seguras), busca `vibedlna.exe` y lanza un PowerShell oculto que espera el cierre,
  reemplaza el ejecutable, relanza y limpia. La app se cierra de forma ordenada si el
  actualizador arrancó. «Copiar dirección» (paleta) copia la URL de descripción real (o la
  local con puerto 8210 si el servidor está detenido) al portapapeles Win32 y lo registra.
- **Tema del sistema y barras de desplazamiento (ronda 14)**: si `settings.json` usa `System`,
  un temporizador de 2 s lee `AppsUseLightTheme` y aplica el cambio de tema en vivo; el botón
  «Cambiar tema» fija un tema explícito y detiene la sincronización (no hay selector `System`
  en la UI). `ScrollThumb` tiene 12 px de área sensible y un pulgar de 3 px, se arrastra con el
  ratón y acepta rueda; las listas de Reproductores (dos paneles), Actividad y Carpetas
  enlazan su `content-y` bidireccionalmente.
- **Teclado y foco (ronda 15)**: Tab y Mayús+Tab recorren los controles con el orden de Slint
  (cabecera/tema → navegación → paleta → controles de la página) y ambos envuelven; Espacio e
  Intro activan botones e interruptores. Verificado con mensajes Win32 en Opciones: botón de
  tema, mantener despierto, cerrar a bandeja, abrir con Windows (registro redirigido), Buscar
  ahora y compartir al abrir; el anillo de foco se ve en capturas de QA. Dentro de la paleta
  Tab sigue atrapado.
- **Servidor conectado a la ventana**: si `autoStartServer` está activo y hay alguna carpeta
  disponible, `DlnaServer` arranca al abrir la app (HTTP en el puerto configurado, 8210 por
  defecto, y SSDP). La cabecera muestra `SERVIDOR EN LÍNEA`, `SERVIDOR DETENIDO` o
  `SIN SERVIDOR`; la portada pasa a «BIBLIOTECA AL AIRE» con la dirección real, y los botones
  **Iniciar servidor** / **Detener servidor** y **Reescanear** controlan el servidor y la
  biblioteca. Al cerrar la ventana se detiene de forma ordenada (byebye SSDP). Cualquier fallo
  al iniciar se muestra en la nota de datos; no se simula ningún estado.
- **Todavía no**: edición de puerto (fijo 8210). La UI aún no muestra el recuento de
  miniaturas ni los metadatos técnicos ni tiene selector `System` de tema (solo se usa si viene
  en `settings.json`). El actualizador está implementado y probado con un mock local y la API
  real de GitHub; la actualización real desde la 0.1.0 a la 0.1.1 se verificó y falta probar una
  actualización desde una release posterior a la 0.1.1 y una prueba en PC limpio/Windows 10.

## Requisitos

- Windows 10/11 x64 (probado en el Windows de desarrollo; falta probar en un Windows 10
  limpio).
- Rust stable con la toolchain GNU, por ejemplo:
  `rustup default stable-x86_64-pc-windows-gnu`.
- **WinLibs POSIX UCRT** (GCC + binutils). Instalación en ámbito de usuario:

  ```powershell
  winget install --id BrechtSanders.WinLibs.POSIX.UCRT --exact --silent --accept-package-agreements --accept-source-agreements --disable-interactivity
  ```

  Hace falta para compilar (`dlltool`, `windres`, `gcc`) y para ejecutar la build debug. El
  `.exe` release actual enlaza estáticamente el runtime GNU y no necesita DLLs de MinGW. No se
  usa MSVC.
  `scripts\cargo.ps1` localiza WinLibs automáticamente; si está en otra ruta, define
  `VIBEDLNA_MINGW_BIN` apuntando a la carpeta que contiene `gcc.exe` y `dlltool.exe`.

## Compilar, probar y ejecutar

Desde `rust/`:

```powershell
.\scripts\cargo.ps1 test --workspace
.\scripts\cargo.ps1 build -p vibedlna-app
.\scripts\cargo.ps1 run -p vibedlna-app
.\scripts\cargo.ps1 test -p vibedlna-core --test dlna_server_http
# SSDP real: abre UDP 1900 y anuncia en la LAN; ignorada por defecto.
.\scripts\cargo.ps1 test -p vibedlna-core --test ssdp_runtime '--' --ignored --nocapture
# Miniatura real con Windows Shell; ignorada por defecto.
.\scripts\cargo.ps1 test -p vibedlna-core --test shell_thumbnail '--' --ignored --nocapture
# Metadatos reales del Shell (WAV y, si VIBEDLNA_TEST_MEDIA apunta a un archivo, ese archivo).
.\scripts\cargo.ps1 test -p vibedlna-core --test shell_metadata '--' --ignored --nocapture
```

`scripts\cargo.ps1` reenvía todos los argumentos a Cargo; en PowerShell, el separador `--`
debe ir entre comillas simples (`'--'`) para que no lo consuma el propio PowerShell.

`run` sin argumentos usa la configuración nativa (con importación de WinForms si es el primer
arranque). Opciones:

```powershell
# Ver la biblioteca sin tocar la configuración real ni importar WinForms:
.\scripts\cargo.ps1 run -p vibedlna-app '--' --data-dir "$env:TEMP\vibedlna-demo" --media "D:\Peliculas" --media "D:\Musica"

# Release (capturas finales y binario de prueba):
.\scripts\cargo.ps1 build -p vibedlna-app --release
.\target\release\vibedlna.exe --help
```

Opciones de la app:

| Opción | Efecto |
|---|---|
| `--data-dir <carpeta>` | Datos aislados en esa carpeta; no importa WinForms. |
| `--media <carpeta>` | Sustituye las carpetas configuradas durante la sesión. Repetible. No se guarda. |
| `--minimized` | Arranca oculta en la bandeja si `minimizeToTray` y `startMinimized` están activos. |
| `--help`, `--version` | Ayuda / versión de la app. |

Variables: `VIBEDLNA_RS_DEV=1` usa las rutas de desarrollo (`VibeDLNA-rs-dev` y la
configuración heredada `VibeDLNA-dev`); `VIBEDLNA_RS_DATA_DIR` fuerza una carpeta de datos
concreta; `VIBEDLNA_RS_QA_OFFSCREEN=1` es solo para QA (abre la ventana en `x = -4000`) y
`VIBEDLNA_RS_QA_SNAPSHOT=<png>` (solo con `--features qa`) captura el framebuffer y sale.
`VIBEDLNA_RS_QA_SECTION=<0|1|2|3|4>` (solo `qa`) abre Inicio/Reproductores/Actividad/
Carpetas/Opciones (el orden visual de pestañas es Inicio, Carpetas, Reproductores,
Actividad y Opciones) y `VIBEDLNA_RS_QA_SNAPSHOT_DELAY_MS=<ms>` retrasa la captura (para
generar actividad real antes del snapshot).
`VIBEDLNA_RS_QA_PALETTE=1` (solo `qa`) abre la paleta al arrancar y
`VIBEDLNA_RS_QA_PALETTE_QUERY=<texto>` fija su consulta para capturarla.
`VIBEDLNA_RS_QA_TRAY=1` fuerza la bandeja en pruebas con ventana offscreen (en QA normal se
omite); `VIBEDLNA_RS_NO_TRAY=1` la desactiva siempre. `VIBEDLNA_RS_STARTUP_KEY=<subclave>`
redirige el inicio con Windows a una clave de prueba; en QA se usa `Software\VibeDLNA-QA\Run`
y en desarrollo `Software\VibeDLNA-rs-dev\Run`, nunca la clave Run real. En uso normal el
valor es `VibeDLNA-rs` dentro de `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
`VIBEDLNA_RS_QA_NO_SSDP=1` es solo para QA: no emite SSDP (el HTTP sigue activo). En uso normal
SSDP está activo. `VIBEDLNA_RS_CACHE_DIR=<carpeta>` redirige la caché de miniaturas (QA).
`VIBEDLNA_RS_UPDATE_API_URL=<url>` redirige `releases/latest` a un mock local (solo loopback
HTTP/HTTPS en QA; en producción solo URLs HTTPS de GitHub);
`VIBEDLNA_RS_QA_UPDATE_AUTOCHECK=1` permite la auto-comprobación al entrar en Opciones en QA
(en QA normal se omite para capturas); `VIBEDLNA_RS_QA_CLIPBOARD_FILE=<archivo>` desvía
«Copiar dirección» a un archivo para no tocar el portapapeles real.
`VIBEDLNA_RS_QA_THEME_KEY=<subclave>` redirige la lectura del tema de Windows
(`AppsUseLightTheme`) a una clave de prueba para QA, sin tocar la preferencia real.
Con `autoStartServer` activo y carpetas disponibles, el servidor arranca
antes de mostrar la ventana; si el puerto está ocupado, el núcleo usa uno libre y la UI
muestra el puerto real. Con `--data-dir` o `VIBEDLNA_RS_DATA_DIR`, la caché de miniaturas
queda dentro de esa carpeta aislada; si no, en `%LOCALAPPDATA%` (nunca se toca la caché de
WinForms) y también guarda los metadatos técnicos. La actividad
(`seguir-viendo.json`, `reproductores.json`) vive en la carpeta de datos de la app
(`%APPDATA%\VibeDLNA-rs`, `VibeDLNA-rs-dev` o `--data-dir`), nunca en la de WinForms.
WinForms y esta app no deben usar el puerto 8210 a la vez.

## Empaquetado y CI

Desde `rust/`:

```powershell
# Formato + 188 pruebas + build release + ZIP + hashes + instalador Inno Setup
.\scripts\package-release.ps1
# Comprueba que la version indicada coincide con rust/Cargo.toml
.\scripts\package-release.ps1 -Version v0.1.1
# Utilidades para iterar sin recompilar o sin instalador
.\scripts\package-release.ps1 -SkipTests -SkipBuild -SkipInstaller
# Firma Authenticode opcional (el .exe y el instalador; SHA-256 + sello DigiCert)
.\scripts\package-release.ps1 -SigningCertificateThumbprint "HUELLA_DEL_CERTIFICADO"
```

Salida en `artifacts/rust-release/`:

| Archivo | Contenido |
|---|---|
| `vibedlna.exe` | Release GNU/WinLibs con icono, versión y descripción generados desde `Cargo.toml`. |
| `LICENSE` | Texto completo de GPL-3.0-only; va dentro del ZIP y del instalador y el instalador lo muestra antes de instalar. |
| `VibeDLNA-rs-windows.zip` (+ `.sha256`) | Portable: `vibedlna.exe`, `LICENSE`, `LEEME.txt`, `TERCEROS.txt`, `OFL-Chivo.txt`, `OFL-ChivoMono.txt`. |
| `VibeDLNA-rs-Setup-0.1.1.exe` (+ `.sha256`) | Instalador Inno Setup 6 en español: AppId y carpeta propios, página de licencia, accesos directos, desinstalador. |
| `SHA256SUMS.txt` | SHA-256 de todos los entregables. |

- La versión sale de `[workspace.package].version` de `Cargo.toml`; `-Version` sirve para
  verificarla y el script falla si no coincide. El recurso de versión del `.exe` se genera en
  `build.rs` (no hay `app.rc` estático).
- Requiere Inno Setup 6 para compilar el instalador (`ISCC.exe` en Program Files, Program
  Files (x86) o `%LOCALAPPDATA%\Programs\Inno Setup 6`). Sin él, `-SkipInstaller` genera el
  resto; sin `-SkipInstaller`, el empaquetado falla para no dejar un paquete incompleto.
- El instalador usa `AppId` propio (`{C7E4B0F2-4D5A-4E8B-9A3C-1F6D2B7E9C44}`), carpeta
  `%LOCALAPPDATA%\Programs\VibeDLNA-rs` y grupo «VibeDLNA nativo» para convivir con
  WinForms mientras dure la migración. Instalación/desinstalación silenciosa:

  ```powershell
  Start-Process .\artifacts\rust-release\VibeDLNA-rs-Setup-0.1.1.exe -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART' -Wait
  & "$env:LOCALAPPDATA\Programs\VibeDLNA-rs\unins000.exe" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
  ```

- El proyecto y los binarios se distribuyen bajo **GPL-3.0-only** (`../LICENSE`). El ZIP y el
  instalador incluyen `LICENSE`, `LEEME.txt`, `TERCEROS.txt` y los textos OFL; el instalador
  muestra la licencia antes de instalar. La firma Authenticode es opcional:
  `-SigningCertificateThumbprint <huella>` firma el `.exe` (antes del ZIP) y el instalador
  (después de ISCC) con SHA-256 y sello DigiCert, usando un certificado con clave privada de
  `CurrentUser\My` o `LocalMachine\My`; `-AllowUntrustedSigningCertificate` sirve solo para
  probar con un certificado autofirmado. Sin el parámetro, los artefactos quedan sin firmar
  (también en CI, que no tiene certificado).
- `.github/workflows/rust-windows.yml` instala Rust GNU y WinLibs 16.2.0 (caché + SHA-256),
  instala Inno Setup con Chocolatey, ejecuta `package-release.ps1` y sube
  `artifacts/rust-release/*` como artefacto `VibeDLNA-rs-windows`; no crea la release. Los tags
  `v0.*` disparan este workflow y los `v1.*` (y superiores) el de WinForms, que sigue publicando
  solo sus paquetes.

## Estructura

```text
vibedlna-core/src/
  media.rs        extensión -> MIME, clase UPnP y tipo (29 extensiones del contrato)
  media_description.rs  MediaTechnicalInfo, MediaProbe y tablas de códecs/atributos DIDL
  settings.rs     AppSettings, normalización, SettingsStore e importación WinForms
  library.rs      escaneo, recuentos, rootKey e IDs D:/F:/R:
  catalog.rs      objetos/hijos DLNA, contención, orden, resumen de raíz y conteo de videos
  client_identity.rs  User-Agent e IP -> Player/VLC/Kodi/desconocido, nombre y clave
  viewing.rs      viendo ahora, seguir viendo, reproductores vistos, frases y JSON
  activity_log.rs  tipos, filtros y registro de sesión de 500 líneas
  app_log.rs      VibeDLNA.log: hora local, append y rotación a 1 MiB
  dlna_xml.rs     description, SCPD, DIDL-Lite, SOAP, escape y Content-Disposition
  http.rs         parser HTTP con límites, respuestas, Range y fechas RFC 1123
  ssdp.rs         NOTIFY alive/byebye, M-SEARCH, socket multicast real
  watcher.rs      supervisor de raíces: notificación nativa, sondeo de red, rearme y debounce
  thumbnail.rs    caché SHA-256, índice JSON atómico, duración/técnicos, proveedores y extras DIDL
  warmup.rs       calentamiento en segundo plano (máx. 2), avisos de fallo y parada ordenada
  windows_thumbnail.rs  IShellItemImageFactory + GDI + JPEG 320×180 (calidad 86)
  windows_media.rs  IPropertyStore: System.Media.Duration, System.Video.* y System.Audio.*
  dlna_server.rs  listener TCP, rutas, ContentDirectory, ConnectionManager y medios
vibedlna-core/tests/
  dlna_server_http.rs  integración HTTP real sobre 127.0.0.1
  ssdp_runtime.rs      humo SSDP real (ignorada por defecto)
  shell_thumbnail.rs   miniatura real Windows Shell (ignorada por defecto)
  shell_metadata.rs    metadatos reales del Shell (WAV y archivo opcional; ignoradas)
vibedlna-app/
  ui/app.slint    toda la UI: tokens, navegación, cinco pantallas, paleta y teclado
  src/main.rs     arranque, CLI, callbacks, servidor, navegación y puente con Slint
  src/activity.rs sesión de 500 líneas, sink de registro y aviso a la UI
  src/folder_picker.rs  diálogo nativo IFileOpenDialog (FOS_PICKFOLDERS)
  src/bin/qa_render.rs  captura sin ventana con el backend de pruebas (feature qa)
  src/view_model.rs  textos, filas, formatos, actividad, ajustes y catálogo/búsqueda de la paleta
  src/platform.rs    tema, instancia única, inicio con Windows, energía, portapapeles y aviso de duplicado
  src/updater.rs     actualizador: versión/tag, assets nativos, WinHTTP, SHA-256, ZIP y script de reemplazo
  assets/         app.ico, symbol.svg, app-icon.svg, search.svg
  fonts/          Chivo, Chivo Mono y licencias OFL
  build.rs        compila Slint y genera el recurso de icono/versión desde Cargo.toml
installer/
  VibeDLNA-rs.iss instalador Inno Setup 6 de la app nativa (identidad propia)
packaging/
  LEEME.txt       guía de usuario para ZIP e instalador (@VERSION@ se sustituye)
  TERCEROS.txt    aviso de componentes de terceros y licencias
scripts/
  cargo.ps1       Cargo con WinLibs en el PATH
  package-release.ps1  valida, prueba, compila release, ZIP, hashes e instalador
  qa-fixture.ps1  genera una biblioteca sintética (solo QA)
  qa-capture.ps1  captura y pulsaciones de la app fuera de pantalla (solo QA)
screenshots/      capturas limpias de las fases 2–3 y su README
```

## Pruebas y QA sin interrumpir el escritorio

`scripts\cargo.ps1 test --workspace` ejecuta **188 pruebas** (104 unitarias de
`vibedlna-core`, 21 de integración HTTP del servidor y 63 de `vibedlna-app`) y deja **4
ignoradas** (SSDP real, miniatura Shell real y dos de metadatos Shell, que se lanzan a mano
con `'--' --ignored --nocapture`). Incluyen normalize/importación, UUID, BOM, permisos, IDs,
catálogo, DIDL/SOAP, Range, Browse, medios, miniaturas/caché/warmup, metadatos técnicos
(tablas de códecs, duración, resolución, bitrate, canales, JSON), auto-rescan (sondeo,
raíces que aparecen/desaparecen y rearme nativo), actividad
(identidad de clientes, reglas de «viendo/seguir viendo», 416, persistencia y frases,
clasificación/filtros del registro, sesión de 500, `VibeDLNA.log` y su rotación, formatos
de tiempo/porcentaje/«hace…», meta de reproductor, alta/baja de carpetas sin duplicados,
rechazo de apagar el último tipo compartido, filas de Carpetas con/sin escaneo y validación
del nombre en la TV, catálogo de la paleta, búsqueda sin acentos, prioridad de resultados,
normalización y selección/contadores, comando de inicio con Windows, ida y vuelta del registro
en clave de prueba, instancia única, API de energía, política de mantener despierto y
`--minimized`), actualizador (versiones/tags, selección de assets nativos, allowlist,
estados, extracción ZIP con deflate/CRC y rechazo de rutas inseguras, SHA-256 y script de
reemplazo) y los textos/etiquetas de estado del servidor. La app
tiene además un modo de QA que la coloca fuera de pantalla:

```powershell
# Biblioteca sintética (archivos de ceros, no reproducibles):
.\scripts\qa-fixture.ps1 -Reset

# Captura de la UI con esa biblioteca, sin tocar %APPDATA% real:
.\scripts\qa-capture.ps1 -Out "$env:TEMP\vibedlna-oscuro.png" -DataDir "$env:TEMP\vibedlna-qa\data" `
  -MediaDirs "$env:TEMP\vibedlna-qa\media\Peliculas", "$env:TEMP\vibedlna-qa\media\Musica", "$env:TEMP\vibedlna-qa\media\Series"

# Cambiar a claro y capturar; -Rescan pulsa Reescanear (con -AddFileBeforeRescan añade un archivo antes).
.\scripts\qa-capture.ps1 -Out "$env:TEMP\vibedlna-claro.png" -DataDir "$env:TEMP\vibedlna-qa\data" `
  -MediaDirs "$env:TEMP\vibedlna-qa\media\Peliculas", "$env:TEMP\vibedlna-qa\media\Musica", "$env:TEMP\vibedlna-qa\media\Series" -ToggleTheme
```

`qa-capture.ps1` abre la ventana con `VIBEDLNA_RS_QA_OFFSCREEN=1` por defecto y usa
`PrintWindow`; `-OnScreen` solo debe usarse si se quiere ver la ventana. El snapshot de QA
aparta la ventana automáticamente aunque no se pase la variable de off-screen. Las coordenadas de
clic corresponden al layout fijo de `ui/app.slint` (botón de tema en la cabecera y botón de
reescaneo secundario en la banda naranja, `y = 192` con el layout actual); si cambian, hay que
actualizar las dos líneas indicadas al inicio del script. El script activa
`VIBEDLNA_RS_QA_NO_SSDP=1` mientras dura la captura, así que no emite SSDP; el servidor HTTP
sí arranca si la configuración lo pide, y redirige la caché de miniaturas a
`%TEMP%\vibedlna-qa\cache` (`VIBEDLNA_RS_CACHE_DIR`) para no tocar `%LOCALAPPDATA%` real. El
modo de QA no cambia el comportamiento normal de la app.

Para capturas limpias de cliente (las de `screenshots/`), compila con la feature `qa` y pide
un snapshot del framebuffer; no incluye el OSD del entorno:

```powershell
.\scripts\cargo.ps1 build -p vibedlna-app --features qa --bin vibedlna
$env:VIBEDLNA_RS_QA_OFFSCREEN = '1'
$env:VIBEDLNA_RS_QA_SNAPSHOT = "$env:TEMP\vibedlna\captura.png"
.\target\debug\vibedlna.exe --data-dir "$env:TEMP\vibedlna\datos" --media "$env:TEMP\vibedlna\media\Peliculas"
```

También se puede renderizar sin ventana con el backend de pruebas software:

```powershell
.\scripts\cargo.ps1 build -p vibedlna-app --features qa --bin qa_render
.\target\debug\qa_render.exe --out "$env:TEMP\vibedlna\render.png" --theme light --media "$env:TEMP\vibedlna\media\Peliculas"
# --width 1080 --height 690 comprueba el layout mínimo.
```

**Sobre el OSD `NORMAL` y el renderer:** el OSD `NORMAL` que este equipo pinta en la esquina
superior derecha de las ventanas OpenGL de Slint no lo dibuja la app: es una superposición del
entorno gráfico. Desde la ronda 18 la app fuerza el renderer **software** de winit, que no usa
OpenGL para dibujar y evita ese OSD; `SLINT_BACKEND` (por ejemplo `winit-femtovg`) permite pedir
otro backend explícitamente. Las capturas de cliente se toman del framebuffer de la app; el
recorte `fase-2-ventana-titulo.png` es la cabecera integrada de 64 px de una de ellas.

Los datos y capturas de QA viven en `%TEMP%` (`vibedlna-qa`, `vibedlna-rust-qa`); no se
versionan.

## Migración de datos

La app Rust nunca escribe en `%APPDATA%\VibeDLNA`. La importación es de solo lectura y única:
una vez existe `%APPDATA%\VibeDLNA-rs\settings.json`, los cambios posteriores en WinForms no
se reimportan. El mapeo de campos y las reglas están en
[`../MIGRACION_RUST.md`](../MIGRACION_RUST.md#6-datos-y-migración).

## Límites actuales

- El servidor DLNA/UPnP **ya está conectado a la ventana** y usa el puerto 8210; por eso esta
  app y WinForms no deben ejecutarse a la vez con la misma configuración. Miniaturas,
  calentamiento, metadatos técnicos, actividad de reproducción y auto-rescan están
  implementados, y la UI tiene las cinco pantallas (Inicio, Carpetas, Reproductores,
  Actividad y Opciones), la paleta de comandos, las tareas de Windows, el actualizador, la barra
  de desplazamiento arrastrable, el tema del sistema en vivo y la navegación con Tab/Mayús+Tab;
  faltan el teclado físico y el lector de pantalla (Tab/Mayús+Tab ya validados con mensajes
  Win32), la interfaz interactiva del instalador, la validación con el reproductor Android/TV,
  Windows 10/PC limpio y un certificado de firma Authenticode real; la release v0.1.1 ya está
  publicada bajo GPL-3.0-only y sin firmar. La barra de título es propia: el doble clic en la
  cabecera no maximiza (se usa el botón) y el arrastre/redimensionado usan `WindowMoveArea` y
  `resize-border-width` de Slint.
  SSDP está activo en uso normal; QA lo
  desactiva con `VIBEDLNA_RS_QA_NO_SSDP=1`.
- **Actividad, pantallas y registro**: las cinco pantallas existen. La búsqueda de Actividad solo mira el mensaje (sin distinguir
  mayúsculas y sin plegar acentos, como WinForms); las flechas entre píldoras sí están
  implementadas; el desplazamiento funciona con rueda o arrastre sobre el contenido y, desde la
  ronda 14, también arrastrando el pulgar de `ScrollThumb` (probado en los dos paneles de
  Reproductores; Actividad y Carpetas usan el mismo componente).
  La sesión (500 líneas) vive en memoria y no lee el log
  antiguo. `VibeDLNA.log` guarda IP, rutas y títulos en texto claro (sin cifrado), con hora
  local, saltos LF (WinForms CRLF) y un solo anterior de hasta 1 MiB; cada mensaje del
  servidor se escribe de forma síncrona en su hilo. `VIBEDLNA_RS_QA_SECTION` solo existe en
  la QA build. Con el servidor detenido, Reproductores lee los JSON cada 2 s mientras está
  visible, sin escribirlos; no se importan los JSON de WinForms. Las escrituras de actividad
  son síncronas en el hilo HTTP (paridad) y `stop()` no espera peticiones en vuelo.
- **Auto-rescan y espera de carpetas**: el sondeo de red es cada 10 s (un cambio puede tardar
  ese tiempo; no se probó contra un SMB/UNC real), recorre el árbol en cada pasada y omite
  enlaces/puntos de unión. El arranque espera a la línea base de sondeo (puede notarse con una
  red lenta). La espera de carpetas y los `is_dir()` del arranque/botón son síncronos: con una
  ruta UNC caída pueden bloquear la interfaz hasta el timeout de Windows. El debounce de
  150 ms retrasa avisos en copias continuas. El interruptor de `autoScan` está en Carpetas;
  cambiarlo reinicia el servidor y los vigilantes. Apagado no oculta archivos nuevos al
  navegar (enumeración en vivo, como WinForms), solo evita el reescaneo y `UpdateID`.
- **Miniaturas**: dependen de los handlers de Windows; si no hay miniatura real el ítem sigue
  navegable sin artwork (nunca se usa un icono genérico). La caché no tiene purga ni se
  comparte con WinForms. No se probaron los 29 formatos ni transparencia real; el proveedor
  descarta el alfa. Un cierre espera a las operaciones de Shell en curso (sin timeout).
- **Metadatos**: dependen de los handlers de propiedades del Shell; lo que no expongan se
  omite (WAV PCM no tiene nombre de códec y no emite `dc:description` aunque sí duración y
  canales). Solo se probaron WAV PCM y MP4 H.264/AAC en este equipo; los demás códecs están
  cubiertos con vectores puros. Un audio sin `System.Video.TotalBitrate` puede quedarse sin
  `res@bitrate` (paridad: no se lee `System.Audio.Bitrate`). Si un archivo conserva tamaño y
  mtime no se vuelve a medir; lo medido como desconocido no se reintenta salvo cambio de
  contenido. La UI aún no muestra estos datos.
- **Carpetas y Opciones**: el diálogo nativo de carpeta compila y está conectado, pero no se
  abrió en QA (es modal y visible); faltan pruebas manuales de cancelación y rutas UNC. El
  cambio de nombre no se pudo teclear con `WM_CHAR` en E2E; su validación está en pruebas
  unitarias. Si `--media` está activo, la pantalla Carpetas muestra las guardadas y una nota,
  pero el servidor sigue sirviendo las de `--media` durante la sesión. Guardar `settings.json`
  puede fallar si otro proceso lo bloquea sin compartir borrado: la app avisa y revierte la
  memoria, pero no reintenta. No se edita el puerto (8210); no hay selector `System` de tema en
  la UI, aunque si el JSON guarda `System` el tema sigue a Windows en vivo.
- **Paleta y teclado**: el catálogo tiene los 11 comandos de WinForms, incluidas «Copiar
  dirección» y «Buscar actualizaciones». La tarjeta calcula su alto con el contenido (11
  filas caben a 690 px) y no tiene desplazamiento interno; si el catálogo crece más habrá
  que añadirlo. El puntero al pasar por una fila no mueve la selección (solo el clic). La
  normalización cubre acentos latinos y ligaduras habituales, no todo Unicode. El tecleo,
  Ctrl+K, flechas, PageUp/PageDown, Intro y Escape se validaron con mensajes Win32 sobre la
  ventana real, no con teclado físico; dentro de la paleta Tab/Mayús+Tab se consumen para
  mantenerla modal y fuera de ella se validaron en la ronda 15. La paleta no se cierra al
  perder el foco de la ventana (WinForms sí). El
  buscador de Actividad no se probó escribiendo. «Copiar dirección» no muestra toast global:
  si Opciones está visible actualiza su nota y siempre escribe en el registro.
- **Tareas de Windows (ronda 10)**: la bandeja es un `SystemTrayIcon` de Slint; las acciones
  de su menú (Mostrar, Iniciar/Detener servidor, Salir) y el clic izquierdo están cableados a
  las mismas acciones que la ventana, pero no se pulsaron interactivamente en QA. En uso
  normal el icono está siempre presente; en QA se omite salvo `VIBEDLNA_RS_QA_TRAY=1`. El
  aviso modal de instancia duplicada no se mostró en QA (la segunda se lanzó con
  `--minimized`). El inicio con Windows se probó contra una clave de registro redirigida, no
  contra el arranque de sesión real de Windows; usa el valor propio `VibeDLNA-rs` y no lee ni
  borra el `VibeDLNA` de WinForms. La protección de energía se verificó por sus mensajes de
  transición y la API, sin medir la suspensión real; revisa cada 2 s (hasta ~2 s de retardo).
  El instalador ya existe y se probó en local; la release v0.1.1 está publicada (sin firmar).
- **Actualizador y portapapeles (ronda 11)**: la release nativa v0.1.0 se publicó el
  31-12-2026; la app la consultó en GitHub y registró «Actualizaciones: Revisado hoy a las
  16:21 · estás al día». En la ronda 18 la 0.1.0 detectó la 0.1.1 publicada, la descargó del
  ZIP real y se actualizó y relanzó en una copia aislada; falta probar una actualización desde
  una release posterior a la 0.1.1. Sí se probaron la consulta real HTTPS a la API (que antes
  devolvía `v1.1.1` de WinForms y se mostraba como no compatible), la descarga con
  redirect 302 desde un mock local, SHA-256/tamaño, extracción ZIP y, en la ronda 12, la
  autoactualización completa usando el **ZIP empaquetado real** como release simulada
  (reemplazo y relanzamiento del release real en offscreen con PID nuevo, HTTP activo y cierre
  limpio). La ruta del actualizador que lanza `VibeDLNA-rs-Setup-*.exe` sigue sin ejecutarse
  (el instalador se probó por separado en silencio). El ZIP propio no admite ZIP64 y limita a
  256 MiB por entrada y 512 MiB extraídos. El script de reemplazo no conserva argumentos de
  arranque (igual que WinForms). El portapapeles real del usuario no se tocó en QA: la copia
  se desvió a un archivo (`VIBEDLNA_RS_QA_CLIPBOARD_FILE`); la API Win32 está compilada pero
  la copia real queda pendiente de prueba manual. En la ronda 13 se probaron además 8
  escenarios de fallo (tag/JSON/API 500, SHA-256, tamaño, ZIP sin exe, ZIP inválido y asset
  500): mensajes correctos, app viva y ejecutable intacto.
- **Empaquetado, instalador y CI (rondas 12–17)**: `package-release.ps1` genera ZIP, hashes e
  instalador y falla si la versión no coincide con `Cargo.toml`. El instalador se probó en
  silencio (instalación, archivos, accesos directos, ejecución, desinstalación y registro) y,
  en la ronda 16, la reinstalación silenciosa con la app en marcha: el instalador cierra la
  app, reemplaza los archivos y no la relanza (~2,5 s). En la ronda 17 se añadió GPL-3.0-only:
  el instalador muestra la licencia y el ZIP y la instalación incluyen `LICENSE`; se comprobó
  el archivo instalado y su hash. Sigue sin probarse su interfaz interactiva ni la ruta del
  actualizador que lanza el instalador. La release **v0.1.1** se publicó el 31-12-2026 como app
  aparte, sin firmar; la 0.1.0 anterior sigue disponible. La firma Authenticode opcional se
  probó con un certificado autofirmado temporal (firmante y sello DigiCert presentes; cadena no
  confiable, esperado). Los tags `v0.*` disparan el workflow de Rust y los `v1.*` el de
  WinForms; el workflow de Rust pasó en Actions en `main` y en el tag `v0.1.1` (con `rustfmt`
  instalado en el runner). El instalador 0.1.1 se compiló pero no se reejecutó sobre una
  instalación real para no tocar la del usuario; su lógica no cambió desde la ronda 17. Windows
  10/PC limpio sigue sin probarse; la build debug requiere WinLibs en el PATH.
- **Tema del sistema y barras (ronda 14)**: el tema se refresca cada 2 s solo si el ajuste es
  `System` (hasta ~2 s de retardo; si falla la lectura se usa oscuro); el botón fija un tema
  explícito y detiene la sincronización. El E2E usó `VIBEDLNA_RS_QA_THEME_KEY` y no tocó la
  preferencia real de Windows. La barra se probó con arrastre de ratón en los dos paneles de
  Reproductores y con rueda sobre ella; no se probó arrastre táctil, clic en la pista para
  saltar, ni arrastre en Actividad/Carpetas (mismo componente). Las capturas estáticas no
  cambiaron.
- No se probó un cambio real de la preferencia de tema de Windows (el E2E usó
  `VIBEDLNA_RS_QA_THEME_KEY`); el refresco tarda hasta 2 s y un tema explícito deja de seguir
  al sistema.
- Inicio resume hasta cinco carpetas y lo advierte cuando hay más; la lista completa con
  desplazamiento está en la pantalla Carpetas.
- El `.exe` release actual (16,4 MB; 16.351.744 bytes) enlaza estáticamente el runtime GNU y
  solo depende de DLLs de Windows (30, incluida `winhttp.dll`); se lanzó sin WinLibs en el PATH
  y se probó de extremo a extremo con la ventana fuera de pantalla. La build debug y el wrapper
  de Cargo sí usan WinLibs. El ZIP portable y el instalador se probaron en local (rondas 12,
  16 y 17, incluida la reinstalación silenciosa con la app en marcha y la licencia instalada);
  en la ronda 18 se probó el ZIP release 0.1.1 en offscreen. Falta probarlos en un Windows 10
  x64 limpio.
- **Renderer**: la app usa el renderer software de Slint por defecto; el OSD `NORMAL` de las
  ventanas OpenGL de este entorno ya no aparece. `SLINT_BACKEND` permite forzar OpenGL (y
  entonces volvería el OSD en este equipo).
- **Barra de título integrada**: los botones minimizar, maximizar/restaurar y cerrar y el tema
  se probaron con clics Win32; el arrastre con `WindowMoveArea` y el redimensionado con
  `resize-border-width` usan la API de Slint y no se midieron con ratón real en QA automático.
  El doble clic en la cabecera no maximiza; para eso está el botón.
- El foco y los atajos Espacio/Intro están implementados en `ActionButton` y en los
  interruptores nuevos (`ToggleSwitch`); `Intro` se verificó con mensajes Win32 sobre el
  botón enfocado. Las flechas en pestañas y píldoras, los atajos de la paleta y el recorrido
  Tab/Mayús+Tab con Espacio/Intro se verificaron con mensajes Win32. Faltan el teclado físico
  y el lector de pantalla; el arrastre de la barra se probó con el ratón.
- **Licencia**: VibeDLNA se distribuye bajo GPL-3.0-only (texto en [`../LICENSE`](../LICENSE));
  Slint 1.19.1 se usa en su modalidad GPLv3. El ZIP y el instalador incluyen `LICENSE` y
  `TERCEROS.txt`, y el instalador muestra la licencia antes de instalar. La release v0.1.1 está
  publicada sin firma Authenticode.
- No se probó todavía con VibeDLNA Player ni con una TV física.
