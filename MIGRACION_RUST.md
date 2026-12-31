# Migración de VibeDLNA a Rust

> Resumen ejecutivo, artefactos y pendientes: [`ESTADO_MIGRACION_RUST.md`](ESTADO_MIGRACION_RUST.md). Última release: [v0.1.1](https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.1) (31-12-2026, GPL-3.0-only, sin firmar); anterior: [v0.1.0](https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.0).

Actualizado: 2026-12-31. **Estado: fase 1 completada; fase 2 en curso; fase 3 con las cinco pantallas, la paleta de comandos (Ctrl+K) y la navegación por teclado implementadas; fase 4 con las tareas de Windows y el actualizador implementados; fase 5 con la release nativa v0.1.1 publicada, ZIP portable, instalador Inno Setup y workflow de CI de Rust.** El servidor
DLNA/UPnP (HTTP, SSDP, ContentDirectory, ConnectionManager y medios con Range) está portado
y probado en `vibedlna-core` **y conectado a la ventana nativa** (autoarranque, estado y
dirección reales, iniciar/detener, rescan, miniaturas con calentamiento Windows Shell y
auto-rescan robusto con espera de carpetas, metadatos técnicos medidos por Shell y publicados
en el DIDL, y actividad de reproducción: «viendo ahora», «seguir viendo», reproductores vistos
y mensajes). La ventana nativa ya tiene **navegación** y pantallas de **Inicio, Carpetas,
Reproductores, Actividad y Opciones** con datos reales, gestión persistente de carpetas, tipos
compartidos, auto-rescan, nombre y autoarranque, **paleta de comandos** (botón «Buscar o
ejecutar», Ctrl+K, búsqueda sin acentos, flechas/Intro/Esc) y navegación con flechas en
  pestañas y filtros, y escribe `VibeDLNA.log` (con rotación). La app ya tiene **instancia
  única, bandeja del sistema con menú, cierre a bandeja, arranque con `--minimized`, inicio con
  Windows, protección de energía, actualizador de GitHub y copia de la dirección al
  portapapeles**; la paleta cubre los 11 comandos de WinForms, la barra de desplazamiento de las
  listas se arrastra con el ratón y, con el tema en `System`, la app sigue el tema de Windows en
  vivo. La ventana usa una **barra de título integrada** en la cabecera (sin marco nativo) y el
  **renderer software** por defecto, que evita el OSD `NORMAL` de OpenGL del entorno. La fase 5
  produce un release reproducible con ZIP portable, hashes, instalador Inno Setup y workflow de
  CI de Rust; la reinstalación silenciosa con la app en marcha se verificó en la ronda 16. La
  **última release es v0.1.1** (la v0.1.0 sigue disponible), publicada como app aparte, bajo
  **GPL-3.0-only** y sin firmar; WinForms 1.1.1 sigue siendo la app operativa. La 0.1.0 se
  actualizó a la 0.1.1 con el actualizador real. Faltan la validación con el reproductor/TV, la
  validación del auto-rescan en SMB real, las pruebas manuales de portapapeles/bandeja/instalador
  interactivo y la prueba en Windows 10/PC limpio, y un certificado de firma real.

## 1. Decisiones acordadas

| Tema | Decisión |
|---|---|
| Interfaz | **Nativa en Rust con Slint** (sin Tauri, sin WebView2, sin reutilizar el prototipo web como UI). |
| Alcance | **Reescritura limpia** de código y datos propios: crates nuevos, carpeta de datos nueva, sin deuda de la UI WinForms. |
| Toolchain | **Sin MSVC**: `stable-x86_64-pc-windows-gnu` + WinLibs (GNU/UCRT) para binutils y compilador C. |
| Windows | **Windows 10 y 11 x64**. |
| Frontera | Se conserva la interoperabilidad **DLNA/UPnP con VibeDLNA Player** (Android TV): UUID persistente, IDs, rutas, puerto 8210, rangos, miniaturas, etc. La app WinForms sigue disponible hasta tener paridad. |
| Publicación | Sin commit, push, tag ni release durante la migración; la release nativa v0.1.0 se publicó el 31-12-2026 con pedido explícito (GPL-3.0-only, sin firmar). |

### Qué significa aquí «reescritura limpia»

La limpieza aplica al **código y a los datos propios de la app**: no se reutiliza la UI WinForms
ni se arrastran sus archivos de estado. El **protocolo que ve el reproductor Android no se
reinventa**: es la frontera de interoperabilidad acordada y está congelado en
[`contrato_vibedlna_player.md`](contrato_vibedlna_player.md). Si se quisiera cambiar también
ese contrato, habría que modificarlo en los dos repositorios y actualizar el reproductor; no es
lo decidido.

En datos, la app Rust estrena carpeta (`%APPDATA%\VibeDLNA-rs`) y hace una **importación única
y de solo lectura** de la configuración de WinForms en el primer arranque, para no obligar a
reconfigurar carpetas, UUID o puerto.

## 2. Fases

| Fase | Contenido | Estado |
|---|---|---|
| 0. Preparación | Toolchain GNU/WinLibs, prueba de Slint, decisiones de producto. | Hecha |
| 1. Núcleo + shell nativo | Workspace Cargo, ajustes, catálogo, escaneo de biblioteca, IDs del contrato, app Slint con marca Emisora y temas. | **Hecha** (ver §8) |
| 2. Servidor DLNA/UPnP | SSDP, HTTP, `description.xml`, ContentDirectory, recursos con Range, miniaturas, actividad del reproductor. | **En curso**: servidor, miniaturas/calentamiento, metadatos, actividad, auto-rescan robusto (raíces dinámicas, sondeo de red y espera de carpetas) y su interruptor en la UI portados, probados y conectados a la app; faltan la validación con el reproductor/TV y la prueba en SMB real (ver §10) |
| 3. Interfaz completa | Cinco secciones, navegación, selector de carpetas, ajustes, actividad y estados reales. | **En curso**: cinco pantallas reales, alta/baja de carpetas con diálogo nativo, tipos compartidos, auto-rescan, nombre y autoarranque persistentes, **paleta de comandos (Ctrl+K)** y flechas en pestañas y filtros; desde la ronda 18 la cabecera integra la barra de título y el renderer es software por defecto; faltan probar a mano el diálogo nativo, el teclado físico/lector y el portapapeles real (Tab/Mayús+Tab ya validados) |
| 4. Tareas de Windows | Instancia única, bandeja, inicio automático, mantener despierto, inicio minimizado, actualizador. | **Casi cerrada**: instancia única por carpeta de datos, bandeja con menú, cierre a bandeja, `--minimized`, inicio con Windows (`HKCU\...\Run` valor `VibeDLNA-rs`), mantener despierto y actualizador de GitHub implementados; la release v0.1.1 está publicada y la actualización real 0.1.0→0.1.1 se verificó; faltan pruebas manuales de bandeja/portapapeles y una actualización desde una release posterior a la 0.1.1 |
| 5. Empaquetado y CI | Release GNU, DLLs/runtime, instalador, zip y hash, workflow de Actions, prueba en PC limpio y Windows 10. | **Release v0.1.1 publicada** (GPL-3.0-only, sin firmar): `package-release.ps1` genera ZIP, `LICENSE`, hashes e instalador Inno Setup; `rust-windows.yml` prueba y empaqueta en Actions. Faltan Windows 10/PC limpio y un certificado de firma real |

## 3. Lo que ya funciona (fases 1–2)

- **Workspace Rust** en `rust/` con dos crates:
  - `vibedlna-core`: configuración local, catálogo de medios, escaneo de biblioteca, IDs del
    contrato y servidor DLNA/UPnP (HTTP/SSDP). Sin dependencias de interfaz.
  - `vibedlna-app`: shell nativo Slint, view model y lectura del tema del sistema.
- **Configuración**: settings propios con validación (UUID, puerto, carpetas duplicadas),
  guardado en `%APPDATA%\VibeDLNA-rs\settings.json`, importación única desde
  `%APPDATA%\VibeDLNA\settings.json` y aislamiento de datos para QA.
- **Biblioteca**: escaneo recursivo real de carpetas, sin abrir archivos de medios; conteo de
  videos, audios e imágenes según las preferencias de tipo; tamaños; carpetas ausentes o sin
  permiso marcadas como tales (incluida una raíz cuyo `read_dir` falla aunque sus metadatos se
  lean); omisión de enlaces y directorios con punto de unión; los archivos con atributo reparse
  (marcadores de OneDrive) sí se cuentan; aviso de entradas que no se pudieron leer.
- **IDs estables**: `R:<key>`, `D:<b64url>` y `F:<b64url>` con el vector del contrato
  comprobado en pruebas.
- **App nativa Slint**:
  - Marca **Emisora**: símbolo monocromo en la cabecera, icono de app en la barra de título y
    en el ejecutable (ICO multirresolución), recurso de versión de Windows.
  - **Chivo** y **Chivo Mono** embebidas (licencia OFL incluida).
  - Dirección **«Bahía de señal»** adaptada a ventana nativa: banda naranja, bahía oscura de
    lecturas, módulos de rack; **tema claro y oscuro** (la bahía es oscura en ambos).
  - Cabecera con dispositivo, versión `0.1.0`, fase y cambio de tema; pie con ruta de datos y
    origen de la configuración.
  - **Servidor conectado**: chip de estado real (`SERVIDOR EN LÍNEA`, `SERVIDOR DETENIDO` o
    `SIN SERVIDOR`), botón principal **Iniciar servidor / Detener servidor**, dirección
    `http://<ip>:<puerto>` visible y botón secundario **Reescanear**. Si `autoStartServer`
    está activo y hay alguna carpeta disponible, el servidor arranca al abrir la app; al
    detenerlo o cerrar la ventana se para de forma ordenada (byebye SSDP). Con el servidor
    activo, la portada pasa a «BIBLIOTECA AL AIRE» y la bahía indica «Servidor DLNA activo;
    esperando reproductor.»; con el servidor detenido y carpetas disponibles, el detalle lo
    dice y la portada invita a iniciarlo. Un fallo al iniciar se muestra en la nota de datos.
  - **SSDP activo en uso normal**; solo QA lo desactiva con `VIBEDLNA_RS_QA_NO_SSDP=1` (y las
    pruebas del núcleo usan `DlnaConfig::for_test` o la prueba opt-in).
  - **Miniaturas y calentamiento**: al arrancar (o reiniciar) el servidor se recorre la
    biblioteca compartida y se generan en segundo plano miniaturas JPEG 320×180 mediante
    Windows Shell, con caché por SHA-256 del contenido en
    `%LOCALAPPDATA%\VibeDLNA-rs\ThumbnailCache` (con `--data-dir` la caché queda aislada en
    `<data-dir>\ThumbnailCache`, y en desarrollo se usa `VibeDLNA-rs-dev`). El índice
    `index.json` evita rehashear y regenerar; el DIDL anuncia `upnp:albumArtURI` solo cuando
    el JPG está listo, y `/thumbnail/<sha256>.jpg` los sirve con caché inmutable. Browse y la
    ruta HTTP nunca abren ni hashean el medio.
  - **Metadatos técnicos**: en la misma pasada del calentamiento y antes de la miniatura se
    leen del Shell la duración (`System.Media.Duration`, en ticks de 100 ns), resolución,
    bitrate total, canales y códecs; se guardan en `index.json` (`DurationTicks`, `Technical`)
    y se publican en el DIDL como `res@duration` (`H:MM:SS.mmm`), `res@resolution`,
    `res@bitrate` (bytes/s), `res@nrAudioChannels` y `dc:description` («HEVC · E-AC3 5.1»,
    «H.264 · AAC 2.0»…). Las imágenes se registran como medidas-desconocidas sin consultar el
    Shell. El DIDL omite cada dato ausente; nunca se inventa. Browse y HTTP no miden.
  - **Actividad 1.1.0**: identifica al cliente por `User-Agent` e IP (Player de VibeDLNA,
    VLC, Kodi o IP), deduce «viendo ahora» (GET de vídeo en los últimos 15 s), «seguir
    viendo» (solo el Player, por id y archivo; 7 días, ≤95 %, máximo 50) y reproductores
    vistos (30 días) a partir de los rangos HTTP; persiste `seguir-viendo.json` y
    `reproductores.json` en la carpeta de datos nativa y emite las frases de apertura de
    carpeta, reproducción (con calidad si se conoce) y 416 por el registro del servidor.
    Expone `activity_snapshot()` para la UI; la pantalla de Actividad y la de Reproductores
    ya lo consumen (ronda 7). El clasificador `ActivityLog` (500 líneas, filtros) está
    portado en el núcleo y lo comparte la app.
  - **Auto-rescan robusto**: si `autoScan`/`autoRescan` está activo (por defecto sí, importado
    de WinForms), se vigilan **todas** las raíces configuradas, existan o no. Las locales usan
    notificación nativa de Windows (`FindFirstChangeNotificationW`) con 150 ms de calma para
    fundir ráfagas; las de red (UNC o unidad asignada a un recurso remoto) y las que no
    admiten notificación usan sondeo del árbol cada 10 s. Si una raíz aparece o desaparece
    (disco USB, recurso de red), se avisa para rescanear; al volver se rearma la vigilancia.
    Si un aviso cae dentro del throttle de 500 ms, se reintenta para no perder el estado
    final. El vigilante se arma **antes** del escaneo inicial y los cambios durante ese
    escaneo quedan encolados para un rescan posterior; la ventana no tiene temporizador: el
    callback del servidor pide un refresco silencioso (o lo deja pendiente si ya estaba
    escaneando).
  - **Espera de carpetas al arrancar**: si `autoStartServer` está activo, hay carpetas
    configuradas y ninguna existe todavía, la app no arranca el servidor y comprueba cada
    segundo si alguna aparece; cuando ocurre, arranca el servidor (HTTP/SSDP) y publica el
    contenido. Si ya estaba activo con otras carpetas, el vigilante añade la nueva raíz sin
    reiniciar el servidor. Detener el servidor a mano cancela la espera.
  - **Navegación y pantallas (rondas 7–8)**: barra de pestañas bajo la cabecera con **Inicio**,
    **Carpetas**, **Reproductores**, **Actividad** y **Opciones** (la sección activa lleva
    subrayado naranja). El mapeo interno de secciones es 0 Inicio, 1 Reproductores,
    2 Actividad, 3 Carpetas y 4 Opciones (orden pensado para no romper la QA de la ronda 7).
    **Inicio** conserva la portada, la bahía y el panel de marcha, con alturas ajustadas para
    la barra. **Reproductores** muestra «Vistos en la red» y «Seguir viendo» en dos módulos
    con desplazamiento, con datos reales en vivo (actualización cada 2 s) o los últimos JSON
    guardados si el servidor está detenido. **Actividad** muestra el registro de la sesión
    (más reciente primero, máximo 500) con píldoras Todo/Reproducción/Navegación/Servidor/
    Errores, búsqueda por texto y filas hora/tipo/mensaje coloreadas por tipo.
    **Carpetas** (ronda 8) lista las carpetas compartidas con su estado del último escaneo
    (LED, nombre, ruta, conteos/tamaño, chip `LISTA`/`PARCIAL`/`SIN ESCANEAR`/`SIN ACCESO`/
    `NO DISPONIBLE`, botón `QUITAR`), abre el selector nativo con `AÑADIR CARPETA`, muestra
    una nota si `--media` sustituye las guardadas en la sesión y ofrece los interruptores
    Video/Música/Imágenes y «Detectar cambios solo»; no deja apagar los tres tipos a la vez.
    Se refresca cada 2 s mientras está visible. **Opciones** (ronda 8) tiene «Nombre en la TV»
    con `APLICAR` (vacío no se acepta), «Dirección» real, «Compartir al abrir la app» y el
    panel «Acerca de» con versión y carpeta de datos; desde la ronda 10 incluye una tarjeta
    **WINDOWS** con «Abrir con Windows», «Cerrar la ventana la deja en la bandeja» y «Evitar
    que el PC se suspenda mientras alguien ve algo», y desde la ronda 11 una sección
    **ACTUALIZACIONES** con la versión de la app, el estado de la última comprobación y el
    botón «Buscar ahora» / «Actualizar».
  - **Ajustes persistentes (ronda 8)**: los cambios se guardan siempre en `settings.json`;
    autoarranque solo guarda, mientras que carpetas, tipos compartidos, auto-rescan y nombre
    recrean el servidor si está activo (detener + iniciar con la configuración nueva) y, si no
    estaba activo y quedan carpetas, aplican el efecto y escanean. Si el servidor está parado
    y se cambia una carpeta o un tipo, se actualiza la posibilidad de iniciarlo y se escanea
    con las opciones nuevas. Si el guardado falla, se revierte el estado en memoria, se
    conserva el archivo anterior y se muestra el error; no se deja la UI desincronizada.
  - **Paleta de comandos y navegación por teclado (ronda 9)**: botón «Buscar o ejecutar ·
    Ctrl K» en la barra de navegación y atajo global **Ctrl+K** (se captura en la raíz aunque
    el foco esté en un campo); Ctrl+K o Esc cierran. Modal a pantalla completa con tarjeta de
    640 px, buscador con foco automático, filas de 40 px (título y grupo), selección con barra
    naranja, contador y pie de teclas. Catálogo de 11 comandos (paridad con WinForms): las
    cinco secciones, Iniciar/Detener servidor, Reescanear biblioteca, Copiar dirección, Añadir
    carpeta, Cambiar a tema claro/oscuro y Buscar actualizaciones; los títulos dependen del
    estado real. El alto de la tarjeta se calcula con el contenido, así que las 11 filas caben
    a 690 px. Búsqueda en minúsculas, sin acentos
    latinos ni espacios dobles, ordenada por título, palabras clave y grupo (réplica de
    `CommandSearch`); flechas, PageUp/PageDown, Intro, Esc y Tab atrapado; clic en fila
    ejecuta, clic fuera cierra y el foco vuelve a la pestaña activa. «Copiar dirección» copia
    `server.description_url()` (o la URL local con puerto 8210 si está detenido) y «Buscar
    actualizaciones» navega a Opciones y lanza la comprobación.
  - **Flechas en pestañas y filtros (ronda 9)**: las cinco pestañas se recorren con
    Izquierda/Derecha/Inicio/Fin y las píldoras de Actividad con Izquierda/Derecha/Inicio/Fin,
    moviendo también el foco; el buscador de Actividad conserva sus flechas para mover el
    cursor. En Actividad las filas se alinean arriba y ya no se estiran cuando hay pocas.
  - **Tareas de Windows (ronda 10)**: instancia única por carpeta de datos con mutex con
    nombre (`Local\VibeDLNA-rs-<hash>`); una segunda instancia sale con código 0 y, fuera de
    QA/desarrollo/`--minimized`, muestra el aviso «VibeDLNA ya está abierto. Revisa el área de
    notificación.» (`MessageBoxW`). Bandeja nativa con Slint `SystemTrayIcon` (icono Emisora,
    tooltip «VibeDLNA · compartiendo/detenido», clic izquierdo y menú Mostrar /
    Iniciar-Detener servidor / Salir). «Cerrar la ventana la deja en la bandeja» intercepta el
    cierre (`on_close_requested`): oculta la ventana y mantiene servidor y proceso; con el
    ajuste apagado cierra de verdad. `--minimized` arranca sin mostrar ventana si
    `minimizeToTray` y `startMinimized` están activos y hay bandeja. «Abrir con Windows»
    escribe o borra `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\VibeDLNA-rs` con
    `"<exe>" --minimized`; el nombre del valor es propio para no tocar el `VibeDLNA` de
    WinForms. Al arrancar, el registro manda sobre el JSON y, si está activo, se refresca la
    ruta; un fallo de registro se informa y revierte el interruptor. «Evitar que el PC se
    suspenda mientras alguien ve algo» llama a
    `SetThreadExecutionState(ES_CONTINUOUS|ES_SYSTEM_REQUIRED|ES_AWAYMODE_REQUIRED)` solo si el
    ajuste está activo y `activity_snapshot().watching_now` no está vacío; al terminar se
    restaura `ES_CONTINUOUS`, con mensajes en el registro («PC despierto…» / «El PC vuelve…»).
    En QA la bandeja se omite salvo `VIBEDLNA_RS_QA_TRAY=1` y el registro se desvía a una clave
    de prueba (`VIBEDLNA_RS_STARTUP_KEY` o `Software\VibeDLNA-QA\Run`). `--minimized` está en
    el CLI y en la ayuda.
  - **Actualizador y portapapeles (ronda 11)**: la sección ACTUALIZACIONES de Opciones muestra
    la versión, el estado y un botón `Buscar ahora` que pasa a `Actualizar` si hay una versión
    nueva. La primera vez que se entra en Opciones se comprueba automáticamente (en QA se omite
    salvo `VIBEDLNA_RS_QA_UPDATE_AUTOCHECK=1`). Se consulta la última release de GitHub con
    WinHTTP nativo (HTTPS, User-Agent, cabeceras de API y redirecciones), sin crates HTTP/TLS;
    se elige solo un asset **nativo**: `VibeDLNA-rs-windows.zip`, `VibeDLNA-rs-Setup-*.exe` o
    `vibedlna.exe`. Las releases actuales solo traen paquetes WinForms, así que se informa de
    que hay versión pero no un paquete compatible y **no se ofrece instalar**. Al actualizar se
    descarga, se verifica tamaño y SHA-256, se extrae el ZIP de forma segura (sin rutas fuera de
    destino, límites de tamaño, CRC y deflate propios), se busca `vibedlna.exe`, se comprueba
    que la carpeta del ejecutable sea escribible y se lanza un PowerShell oculto que espera al
    cierre, reemplaza el `.exe`, relanza y limpia. La app se cierra de forma ordenada antes de
    que el script reemplace el binario. «Copiar dirección» usa el portapapeles nativo
    (`CF_UNICODETEXT` vía Win32) y registra «Dirección copiada.»; en QA puede desviarse a un
    archivo con `VIBEDLNA_RS_QA_CLIPBOARD_FILE` para no tocar el portapapeles real.
  - **Registro persistente `VibeDLNA.log`**: cada mensaje del servidor y los mensajes propios
    de la app (arranque, configuración, servidor, espera de carpetas, errores de tema) se
    escriben con fecha y hora local `yyyy-MM-dd HH:mm:ss`, dos espacios y el mensaje; al
    alcanzar 1 MiB se rota a `VibeDLNA.previous.log` (sustituyendo al anterior). Un fallo de
    disco nunca interrumpe la app. La pantalla de Actividad muestra solo la sesión en memoria;
    no lee el archivo.
  - Botón **Reescanear** real: lanza el escaneo en un hilo aparte, deshabilita el botón mientras
    trabaja, llama a `DlnaServer::rescan()` si el servidor está activo y publica el resultado
    en el bucle de eventos de Slint. Estado de solo lectura; no se simula nada.
  - Botones con foco visible y activación por teclado (Espacio/Intro) además de ratón.
  - Texto funcional a 11 px como mínimo (solo la insignia de versión queda a 10 px); foco
  interior de 2 px con contraste ≥3:1; textos sobre naranja sin opacidad; `EN CURSO` y los
    errores usan un token de texto accesible. Se revisaron contrastes por cálculo WCAG.
  - Panel de marcha de la migración «Fase 5 · release 0.1.1 publicada»: pasos 3
    («Servidor DLNA/UPnP») y 4 («Interfaz nativa») en curso y paso 5 («Tareas de Windows»,
    «Quedan PC limpio y firma») pendiente.
  - Tamaño inicial 1180 × 690, mínimo 1080 × 690.
  - Modo de QA `VIBEDLNA_RS_QA_OFFSCREEN=1`: abre la ventana fuera de pantalla para capturas
    automáticas sin interrumpir el escritorio. El snapshot de QA aparta la ventana aunque no se
    pase esa variable.
  - Capturas de QA desde el propio framebuffer de la app (`VIBEDLNA_RS_QA_SNAPSHOT`, feature
    `qa`) y un renderizador sin ventana (`qa_render`). Las imágenes finales están en
    `rust/screenshots/`.
- **Pruebas de la fase 1 (entonces)**: **50 en verde** (31 de `vibedlna-core` + 19 de
  `vibedlna-app`); con el servidor, las miniaturas, los metadatos, la actividad y el
  auto-rescan, las pantallas/log, las tareas de Windows y el actualizador el total actual es
  **188 superadas + 4 opt-in** (§10). Los vectores de
  ID se comparan con el resultado de .NET/Python; hay pruebas de paridad de normalización con
  WinForms, importación, BOM UTF-8, persistencia de reparaciones, escaneo real y textos de
  estado.
- **WinForms** sigue intacta y con sus 118 pruebas en verde (última pasada de la marca); no se
  tocó su lógica en esta fase.

### Lo que todavía no existe en Rust

El servidor HTTP/SSDP/ContentDirectory/ConnectionManager, los recursos con Range, las
miniaturas con calentamiento, los metadatos técnicos (duración/resolución/bitrate/canales/
códecs), la actividad de reproducción y el auto-rescan están en `vibedlna-core`, probados y
arrancados por la ventana nativa (§10); la app además espera a que aparezcan carpetas
configuradas si al arrancar no existe ninguna y las cinco pantallas (Inicio, Carpetas,
Reproductores, Actividad y Opciones) gestionan el servidor, la biblioteca y los ajustes
reales; la paleta cubre los 11 comandos (incluidos «Copiar dirección» y «Buscar
actualizaciones»), la barra de desplazamiento es arrastrable y el tema del sistema se sigue en
vivo; la app tiene instancia única, bandeja, cierre a bandeja, `--minimized`,
inicio con Windows, protección de energía y actualizador de GitHub. La fase 5 ya produce el
ZIP portable, el instalador Inno Setup y un workflow de CI de Rust que sube artefactos sin
publicar; todavía no existen una release nativa publicada, una prueba en Windows 10/PC limpio
ni un certificado de firma real aplicado. La interfaz ya muestra actividad, registro, estado de carpetas y los
interruptores de Windows, pero no los metadatos ni el recuento de miniaturas. El registro de
la sesión no lee sesiones anteriores de `VibeDLNA.log` (igual que WinForms). La pantalla de
Carpetas no edita el puerto (fijo 8210 por contrato); el
diálogo nativo de carpeta, el cambio de nombre, las acciones del menú de bandeja y el
portapapeles real no se automatizaron en QA. Las acciones de bandeja (Mostrar,
Iniciar/Detener, Salir), el aviso modal de instancia duplicada y la copia real al
portapapeles quedan pendientes de prueba manual.

## 4. Arquitectura

```text
rust/
├─ Cargo.toml / Cargo.lock        workspace y versiones fijadas
├─ scripts/
│  ├─ cargo.ps1                   localiza WinLibs y ejecuta Cargo con el PATH correcto
│  ├─ package-release.ps1         valida versión, prueba, compila release, ZIP, hashes e instalador
│  ├─ qa-fixture.ps1              biblioteca sintética (solo QA)
│  └─ qa-capture.ps1              captura y clics fuera de pantalla (solo QA)
├─ installer/
│  └─ VibeDLNA-rs.iss             instalador Inno Setup 6 (AppId y carpeta propios)
├─ packaging/
│  ├─ LEEME.txt                   guía de usuario; @VERSION@ se sustituye al empaquetar
│  └─ TERCEROS.txt                aviso de terceros y licencias
├─ screenshots/                   capturas limpias de fase 2/3 (Inicio, Carpetas, Reproductores, Actividad, Opciones, paleta y título)
├─ vibedlna-core/
│  ├─ src/
│  │  ├─ media.rs                 tipos MIME y clases UPnP admitidos (29 extensiones)
│  │  ├─ media_description.rs    MediaTechnicalInfo, probe inyectable y traducción de códecs/DIDL
│  │  ├─ settings.rs              AppSettings, normalización, store e importación WinForms
│  │  ├─ library.rs               escaneo, recuentos, IDs, vectores del contrato
│  │  ├─ catalog.rs               resolución de objetos/hijos DLNA, orden, contención y raíz
│  │  ├─ client_identity.rs       User-Agent e IP → Player/VLC/Kodi/desconocido, nombre y clave
│  │  ├─ viewing.rs               viendo ahora, seguir viendo, reproductores vistos y JSON
│  │  ├─ activity_log.rs          clasificación y filtros del registro (sesión de 500)
│  │  ├─ app_log.rs               VibeDLNA.log: formato local, append y rotación a 1 MiB
│  │  ├─ dlna_xml.rs              descripción, SCPD, DIDL-Lite, SOAP, escape y protocolInfo
│  │  ├─ http.rs                  lectura/escritura HTTP, límites, Range y fechas
│  │  ├─ ssdp.rs                  NOTIFY alive/byebye, M-SEARCH y socket multicast real
│  │  ├─ watcher.rs               supervisor de raíces: notificación nativa, sondeo de red y rearme
│  │  ├─ thumbnail.rs             caché SHA-256, índice JSON, proveedor inyectable y DIDL de artwork
│  │  ├─ warmup.rs                calentamiento en segundo plano (máx. 2) y avisos de fallo
│  │  ├─ windows_thumbnail.rs     miniatura real con IShellItemImageFactory + GDI + JPEG 320×180
│  │  ├─ windows_media.rs         duración y técnicos reales con IPropertyStore (Shell)
│  │  └─ dlna_server.rs           listener TCP, rutas, ContentDirectory, ConnectionManager, medios y miniaturas
│  └─ tests/
│     ├─ dlna_server_http.rs      integración HTTP en 127.0.0.1 (descripción, Browse, medios…)
│     ├─ ssdp_runtime.rs          prueba de humo SSDP real (ignorada por defecto)
│     ├─ shell_thumbnail.rs       prueba real de miniatura Shell (ignorada por defecto)
│     └─ shell_metadata.rs        prueba real de metadatos Shell: WAV y archivo opcional (ignoradas)
└─ vibedlna-app/
   ├─ build.rs                    compila Slint y genera el recurso de icono/versión desde Cargo.toml
   ├─ assets/                     app.ico, symbol.svg, app-icon.svg, search.svg
   ├─ fonts/                      Chivo variable, Chivo Mono y sus licencias OFL
   ├─ ui/app.slint                toda la interfaz y sus tokens
   └─ src/
      ├─ main.rs                  arranque, CLI, callbacks, servidor, navegación y modelo de Slint
      ├─ activity.rs              sesión de 500 líneas, sinks de registro y aviso a la UI
      ├─ folder_picker.rs         selector nativo de carpeta (IFileOpenDialog, FOS_PICKFOLDERS)
      ├─ bin/qa_render.rs         captura sin ventana con el backend de pruebas (feature qa)
      ├─ platform.rs              tema, instancia única, inicio con Windows, energía, portapapeles y aviso de duplicado
      ├─ updater.rs               actualizador: versión/tag, assets nativos, WinHTTP, SHA-256, ZIP y script de reemplazo
      └─ view_model.rs            textos, filas, formatos, actividad, ajustes y catálogo/búsqueda de la paleta
```

Flujo de un escaneo: `on_rescan` (o arranque) → `start_scan` marca estado y lanza un hilo →
`scan_library` recorre las carpetas → `invoke_from_event_loop` → `apply_scan` actualiza
`AppData` y las filas. Slint solo se toca en el hilo de interfaz. El escaneo no abre archivos
de medios.

Flujo de miniaturas: al arrancar o tras un rescan aceptado, `DlnaServer` invalida las
entradas obsoletas de `ThumbnailCache` y lanza `ThumbnailWarmup` (dos hilos de trabajo). Cada
archivo compartido se hashea (SHA-256, 128 KiB); si faltan duración o técnicos se consulta
`MediaProbe` (`WindowsMediaProbe` en la app: un `IPropertyStore` por archivo; las imágenes no
se consultan) y se registra en `index.json` (`DurationTicks`, `Technical`); por último, si
falta el JPG, se pide a `ThumbnailProvider` (`WindowsThumbnailProvider`). El DIDL consulta
solo `ThumbnailCache::extras` (que exige fuente vigente, índice medido y JPG existente para
el artwork) y `/thumbnail/...` solo `thumbnail_path`: ni Browse ni HTTP abren el medio, lo
hashean, miden o generan miniaturas.

Flujo de auto-rescan: `ChangeWatcher` arma una línea base síncrona de **todas** las raíces
configuradas y lanza un hilo supervisor. Las raíces locales existentes usan un hilo nativo
con `FindFirstChangeNotificationW` (recursivo, altas/bajas/renombrados/escritura/tamaño) y
150 ms de calma; las de red (UNC o unidad asignada a un recurso remoto) o las que no admiten
notificación se sondean cada 10 s con una huella de rutas, tipos, tamaños y fechas. El
supervisor comprueba cada 500 ms las raíces locales: si una aparece, avisa, rearma la
vigilancia y relanza el escaneo; si desaparece, avisa y la retira. `DlnaServer::start` arma el
vigilante antes del escaneo inicial y marca esos cambios como pendientes hasta publicar la
biblioteca. Tras un aviso se llama a `rescan_state`; si el throttle de 500 ms lo rechaza, se
reintenta hasta 1 s para capturar el estado final. Si se acepta, invalida la caché, reconstruye
la `DlnaLibrary`, sube `UpdateID`, relanza conteo y calentamiento y avisa a la UI
(`on_library_changed`). `start_scan` marca un refresco pendiente si ya estaba escaneando y lo
relanza al terminar, sin cambiar el titular en los refrescos automáticos.

Flujo de actividad: cada petición de `ContentDirectory` con XML válido y cada GET/HEAD de
medio identifica al cliente (`User-Agent` + IP). Un `BrowseDirectChildren` de la primera
página de una carpeta (excepto la raíz) emite «abrió …»; un GET de vídeo llama a
`record_video_range` con el inicio del rango, el tamaño y la duración/técnicos de la caché
(sin medir ni abrir el archivo): actualiza «viendo ahora» 15 s, «seguir viendo» si es el
Player y agrupa la frase «reproduce … (calidad)» durante 60 s. Un 416 emite su frase. Al
parar el servidor se guardan los reproductores pendientes; «seguir viendo» se escribe en
cada actualización. `DlnaServer::activity_snapshot()` expone las tres listas a la UI.

Flujo de actividad y registro en la app (ronda 7): los mensajes del servidor (`on_message`) y
los mensajes propios de la app pasan por `ActivitySink::record`, que toma la hora local, los
clasifica, los añade al principio de la sesión (máx. 500), los escribe en `VibeDLNA.log`
(`AppLog`, con rotación a 1 MiB) y avisa al bucle de eventos para recalcular las filas de
Actividad según el filtro y la búsqueda. La pantalla de Reproductores se refresca cada 2 s
mientras está visible: con servidor activo usa `activity_snapshot()`; con el servidor
detenido, `load_saved_snapshot()` lee `seguir-viendo.json` y `reproductores.json` sin
escribirlos. La barra de navegación (`select-section`) cambia de sección y refresca los datos
de Actividad o Reproductores. Los formatos de hora, porcentaje, «hace …» y meta de
reproductor replican `ViewFormat` de WinForms (con pruebas unitarias).

Flujo del actualizador (ronda 11): al entrar por primera vez en Opciones se lanza
`start_update_check` en un hilo (`updater::check_for_update`), que consulta la API con WinHTTP
y publica el resultado en el bucle de eventos. Si hay un asset nativo, el botón cambia a
«Actualizar»; `start_update_install` descarga en otro hilo, verifica tamaño/SHA-256, extrae el
ZIP y lanza el script; al recibir `started`, la app registra el aviso y llama a
`quit_event_loop` para que el script reemplace el `.exe` cuando el proceso termine. El
portapapeles («Copiar dirección») se llama desde el callback de la paleta y escribe el texto
con Win32; en QA puede redirigirse a archivo.

Flujo de empaquetado (ronda 12): `rust/scripts/package-release.ps1` lee la versión de
`rust/Cargo.toml`, valida `-Version`, ejecuta `cargo fmt --check` y `cargo test --workspace`,
compila el release y comprueba `--version` y el `VersionInfo` del `.exe`. Copia el ejecutable,
genera `LEEME.txt` desde la plantilla, copia `TERCEROS.txt` y los textos OFL, crea el ZIP
portable con `Compress-Archive`, compila `installer/VibeDLNA-rs.iss` con ISCC y escribe los
`.sha256` y `SHA256SUMS.txt` en `artifacts/rust-release/`. El recurso de icono/versión del
`.exe` se genera en `build.rs` desde `CARGO_PKG_VERSION`; no hay `app.rc` estático.

Tema y barras (ronda 14): el temporizador de 2 s llama a `refresh_system_theme`, que solo actúa
si `settings.theme == System`; lee `platform::system_prefers_dark()` (registro de Windows o
`VIBEDLNA_RS_QA_THEME_KEY`), actualiza `Theme.dark` y registra «Tema del sistema: claro/oscuro.»;
el botón «Cambiar tema» fija un tema explícito y detiene la sincronización. `ScrollThumb`
calcula el pulgar desde `content-y`; al arrastrarlo o usar la rueda escribe `content-y`, enlazado
bidireccionalmente con el `Flickable` de Reproductores (dos paneles), Actividad y Carpetas.

Flujo del servidor: al arrancar, si `autoStartServer` y hay carpetas disponibles, se crea un
`DlnaServer`; su estado (`ServerInfo`) se comparte entre el hilo de escaneo y la UI. El chip,
el botón y el aviso se actualizan desde `apply_server_chrome`; el detalle y la nota de la
bahía, desde `apply_server_feedback` sobre el view model. `on_toggle_server` inicia o detiene
el servidor en el hilo de interfaz; `on_rescan` llama a `rescan()` y relanza el escaneo; al
salir de `ui.run()` se llama a `stop()`. Si `autoStartServer` está activo pero ninguna carpeta
configurada existe todavía, un temporizador de Slint comprueba cada segundo y, en cuanto
aparece alguna, inicia el servidor con el mismo camino que el botón principal y lanza un
escaneo; detener el servidor a mano cancela la espera.

La app nativa **ya abre el puerto configurado (8210 por defecto) y SSDP** cuando el servidor
está iniciado. Por tanto, no debe ejecutarse a la vez que WinForms si ambas usan el mismo
puerto: la segunda obtendría un puerto alternativo (con aviso en el registro) y podría
duplicar anuncios SSDP. WinForms sigue siendo la app operativa hasta la paridad; para pruebas
aisladas se usa `--data-dir` con un puerto alternativo y `VIBEDLNA_RS_QA_NO_SSDP=1`.

Criterios para las siguientes fases:

- **Fase 2 (en curso)**: el protocolo base, las miniaturas con calentamiento Windows Shell,
  los metadatos técnicos, la actividad de reproducción y el auto-rescan están en
  `vibedlna-core` y conectados a la app (§10). Faltan la validación con el reproductor
  Android/TV y la prueba en SMB real. El interruptor de `autoScan` ya está en Carpetas.
  Mantener
  `port = 8210`, `UDN uuid:<uuid>`, IDs y rutas.
- **Fase 3 (en curso, casi cerrada)**: cinco secciones reales (Inicio, Carpetas,
  Reproductores, Actividad, Opciones), `VibeDLNA.log`, ajustes persistentes, paleta de
  comandos, flechas en pestañas y filtros, barra de desplazamiento arrastrable y tema del sistema
  en vivo. Faltan las pruebas manuales del diálogo nativo, del portapapeles real, del teclado
  físico y del lector de pantalla (Tab/Mayús+Tab ya validados con mensajes Win32). Mantener los
  tokens y la marca o actualizar `DESIGN.md`.
- **Fase 4 (casi cerrada)**: tareas de Windows y ciclo de vida: instancia única (mutex por
  carpeta de datos), cierre ordenado del servidor, bandeja con menú (Slint `SystemTrayIcon`),
  cierre a bandeja, `--minimized`, inicio con Windows (`HKCU\...\Run` valor propio
  `VibeDLNA-rs`), mantener despierto y actualizador de GitHub ya están implementados. La
  release nativa v0.1.1 está publicada y la actualización real 0.1.0→0.1.1 se verificó; faltan
  las acciones manuales de bandeja/portapapeles y una actualización desde una release posterior
  a la 0.1.1.
- **Fase 5 (release publicada)**: `rust/scripts/package-release.ps1` valida la versión, ejecuta
  pruebas y build release, y genera ZIP portable, hashes e instalador Inno Setup;
  `.github/workflows/rust-windows.yml` instala Rust GNU + WinLibs, prueba, empaqueta y sube
  artefactos. La **release v0.1.1** (31-12-2026) está publicada como app aparte, bajo
  GPL-3.0-only y sin firmar; incorpora la barra de título integrada y el renderer software por
  defecto. El workflow de Rust pasó en Actions en `main` y en el tag.
  Faltan la prueba en Windows 10/PC limpio y la firma de código; después, la prueba real con el
  reproductor Android y una TV. El `.exe` release actual enlaza estáticamente el runtime GNU y
  no depende de DLLs de MinGW (ver §8).

## 5. Contrato DLNA/UPnP que se conserva

La fuente de verdad es [`contrato_vibedlna_player.md`](contrato_vibedlna_player.md), idéntico
en ambos repositorios. **No se modificó en esta fase.** Datos verificados/implementados en el
núcleo:

- `UDN = uuid:<AppSettings.Uuid>` persistido; UUID importado de WinForms si existe.
- Servicio `MediaServer:1` y `ContentDirectory:1`; SSDP `239.255.255.250:1900`, alive cada 60 s,
  max-age 1800, byebye al detener: **implementado en `ssdp.rs`** y verificado con una prueba de
  humo real (M-SEARCH multicast, cinco respuestas y parada). La app lo arranca con el servidor
  (SSDP activo en uso normal) y lo detiene al cerrar.
- IDs: `0` raíz virtual; `R:<key>` carpeta compartida; `D:<b64url>` / `F:<b64url>` con
  `{rootKey}|{ruta relativa}` en base64url sin relleno.
- `rootKey`: SHA-256 de la ruta completa normalizada (sin `\\?\`, separador `\`, sin separador
  final salvo en una raíz, mayúsculas), primeros **8 bytes** en hex minúscula (16 caracteres).
  Vector comprobado: `D:\MULTIMEDIA` → `8369d9d881bdf505`.
- Vector de ID comprobado: `F:MDEyMzQ1Njc4OWFiY2RlZnxWaWRlb3NcZGVtby5tcDQ` para
  `0123456789abcdef|Videos\demo.mp4`.
- Los 29 tipos de medios y sus MIME/clases UPnP (12 videos, 9 audios, 8 imágenes) están en
  `vibedlna-core/src/media.rs` y se comparan con `MediaTypes.cs`.
- **IDs heredados**: el contrato exige que los IDs con índice numérico (`R:0`, `0|ruta`)
  sigan resolviendo mientras la lista de carpetas no cambie. El servidor WinForms real
  interpreta la clave numérica como **índice de la posición actual** (sin detectar si la lista
  cambió) y solo acepta `0|ruta` dentro del base64url de `D:`/`F:` (no como ID suelto). El
  catálogo Rust replica eso: `R:0`, `01`, `+0`, ` 0` y los `D:`/`F:` con clave numérica
  resuelven la raíz en ese índice; si la lista se reordena, el ID numérico apunta a otra
  carpeta, igual que en WinForms. Queda pendiente contrastar el orden de hijos: WinForms usa
  colación cultural de .NET y Rust usa minúsculas Unicode, por lo que nombres con acentos,
  mayúsculas o números pueden ordenarse distinto; hay que fijar política y vectores antes de
  cerrar la fase 2.
- Orden estable de hijos (carpetas y luego archivos, por nombre), `BrowseDirectChildren` /
  `BrowseMetadata`, `StartingIndex`/`RequestedCount`, `NumberReturned`/`TotalMatches`/
  `UpdateID`, descripción, SCPD, `sourceProtocolInfo`, `/media/...` con Range 200/206/416,
  `HEAD`, `OPTIONS`, `SUBSCRIBE`/`UNSUBSCRIBE`, auto-rescan por cambios en disco y miniaturas
  (`albumArtURI` y `/thumbnail/<sha256>.jpg`), y metadatos técnicos (`res@duration`,
  `res@resolution`, `res@bitrate`, `res@nrAudioChannels`, `dc:description`):
  **implementados y cubiertos por las pruebas** (§10). La **actividad** (identidad por
  `User-Agent`/IP, «viendo ahora», «seguir viendo», reproductores vistos, 416, JSON en la
  carpeta de datos nativa y frases del registro) también está implementada y probada
  (§10); las pantallas de Actividad y Reproductores y `VibeDLNA.log` ya existen (ronda 7).
  **Pendiente**:
  la validación real con el reproductor Android/TV y el orden de hijos (glosa anterior).
  Los datos que el Shell no conozca se omiten (es válido según el contrato);
  `albumArtURI` se anuncia solo cuando el JPG está listo.

Al portar el servidor habrá que revisar también los archivos de referencia de WinForms:
`DlnaServer.cs`, `SsdpServer.cs`, `DlnaXml.cs`, `DlnaContentLibrary.cs`, `DlnaEntry.cs`,
`MediaTypes.cs`, `ThumbnailCache.cs`, `ThumbnailWarmupService.cs`, `MediaDescription.cs`,
`MediaTechnicalInfo.cs`, `LibraryTracker.cs`, `ViewingActivity.cs`, `ViewingRules.cs`,
`ActivityLog.cs`, `ClientIdentity.cs`, `NetworkHelper.cs`, `PowerKeepAwake.cs`,
`WindowsMediaDurationProvider.cs`, `WindowsThumbnailProvider.cs` y `GitHubUpdateService.cs`.
Las pruebas de contrato existentes están en `VibeDLNA.Tests/AmpliacionDlnaTests.cs` y
`CoreTests.cs`.

## 6. Datos y migración

| Dato | WinForms | Rust (fases 1–2) |
|---|---|---|
| Carpeta de datos | `%APPDATA%\VibeDLNA` (`VibeDLNA-dev` en dev) | `%APPDATA%\VibeDLNA-rs` (`VibeDLNA-rs-dev` con `VIBEDLNA_RS_DEV=1`) |
| Archivo | `settings.json` (PascalCase) | `settings.json` (camelCase) |
| Carpetas | `MediaFolder` + `MediaFolders` | `mediaFolders` (lista unificada, sin duplicados) |
| Identidad | `Uuid` | `uuid` (formato canónico; se regenera solo si es inválido) |
| Puerta | `Port` | `port` (8210 por defecto) |
| Nombre | `DeviceName` | `deviceName` |
| Tipos | `ShareVideos`, `ShareAudio`, `ShareImages` | `shareVideos`, `shareAudio`, `shareImages` |
| Escaneo | `AutoRescanLibrary` | `autoScan` |
| Servidor | `AutoStartServer` | `autoStartServer` |
| Windows | `KeepAwake`, `StartWithWindows`, `MinimizeToTray`, `StartMinimized` | mismos nombres en camelCase, reservados |
| Tema | `ThemeMode` (`System`/`Light`/`Dark`) | `theme` (`system`/`light`/`dark`) |
| Caché de miniaturas | `%LOCALAPPDATA%\VibeDLNA\ThumbnailCache` | `%LOCALAPPDATA%\VibeDLNA-rs\ThumbnailCache` (`-dev` en desarrollo; con `--data-dir`, `<data-dir>\ThumbnailCache`) |
| Actividad: «seguir viendo» | `%APPDATA%\VibeDLNA\seguir-viendo.json` | `<carpeta de datos>\seguir-viendo.json` (`%APPDATA%\VibeDLNA-rs` o `--data-dir`; mismo formato PascalCase, fechas UTC ISO) |
| Actividad: reproductores | `%APPDATA%\VibeDLNA\reproductores.json` | `<carpeta de datos>\reproductores.json` (mismo esquema que WinForms, fechas UTC ISO) |
| Registro de actividad | `%APPDATA%\VibeDLNA\VibeDLNA.log` (+ `VibeDLNA.previous.log`) | `<carpeta de datos>\VibeDLNA.log` (+ `VibeDLNA.previous.log`) |

Comportamiento de la importación:

1. Si existe `%APPDATA%\VibeDLNA-rs\settings.json`, se usa y **no se vuelve a importar**.
2. Si no existe y sí existe la configuración de WinForms, se lee una vez, se normaliza y se
   escribe la configuración nativa. El archivo de WinForms **no se modifica**.
3. Si no existe ninguna, se crea una configuración nueva con UUID nuevo.
4. Si el JSON nativo existe pero está corrupto, se informa del error y no se sobrescribe; la
   UI arranca con valores por defecto y sin guardar cambios de tema para no destruir el
   archivo. La importación no escribe en la carpeta de WinForms.
5. Se acepta un **BOM UTF-8** al inicio del JSON nativo o del heredado. PowerShell/.NET pueden
   escribirlo; se detectó en la prueba end-to-end de importación y se corrigió con pruebas
   específicas (`acepta_un_bom_utf8_en_la_configuracion_nativa` e
   `importa_un_legado_con_bom_utf8`).
6. La normalización replica las reglas de `SettingsService.Normalize` de WinForms: los
   prefijos antiguos `Carpeta DLNA - ` / `Folder DLNA - ` pasan a `VibeDLNA - `; si los tres
   tipos están desactivados se activa `shareVideos`; `MediaFolder` se inserta al principio si
   no está ya en `MediaFolders`; las carpetas se recortan, descartan vacías y deduplican sin
   distinguir mayúsculas. Además, al cargar una configuración nativa se **persiste** cualquier
   reparación (por ejemplo, un UUID inválido) para que el UUID no cambie entre arranques. El
   guardado escribe un temporal y lo renombra de forma atómica, como WinForms.

Opciones de línea de órdenes:

- `--data-dir <carpeta>`: datos aislados, sin importación de WinForms (QA y pruebas).
- `--media <carpeta>`: sustituye las carpetas durante esa sesión; repetible. No se guarda.
- `--help`, `--version`.
- `VIBEDLNA_RS_DEV=1`: usa las rutas `-dev` (desarrollo).
- `VIBEDLNA_RS_QA_OFFSCREEN=1`: QA; no es una opción de uso normal.
- `VIBEDLNA_RS_QA_SNAPSHOT=<archivo.png>`: QA; captura el framebuffer de la app y sale. Solo
  existe si se compila con `--features qa`. `VIBEDLNA_RS_QA_SECTION=<0|1|2|3|4>` abre una
  sección (0 Inicio, 1 Reproductores, 2 Actividad, 3 Carpetas, 4 Opciones; el orden visual de
  pestañas es Inicio, Carpetas, Reproductores, Actividad, Opciones) y
  `VIBEDLNA_RS_QA_SNAPSHOT_DELAY_MS=<ms>` retrasa la captura (100–60000 ms; por defecto 1800)
  para poder generar actividad real antes del snapshot.
- `VIBEDLNA_RS_QA_PALETTE=1` (solo `qa`): abre la paleta al arrancar para capturarla;
  `VIBEDLNA_RS_QA_PALETTE_QUERY=<texto>` fija su consulta inicial (p. ej. `car` o `zzz`).
- `VIBEDLNA_RS_QA_TRAY=1` (solo pruebas): fuerza la bandeja aun con ventana offscreen;
  en QA normal la bandeja se omite. `VIBEDLNA_RS_NO_TRAY=1` la desactiva siempre.
  `VIBEDLNA_RS_STARTUP_KEY=<subclave>` redirige el inicio con Windows a una clave de prueba;
  sin ella, cualquier variable de QA usa `Software\VibeDLNA-QA\Run` y desarrollo usa
  `Software\VibeDLNA-rs-dev\Run`, nunca la clave Run real. En uso normal la clave real es
  `Software\Microsoft\Windows\CurrentVersion\Run` y el valor `VibeDLNA-rs`.
- `VIBEDLNA_RS_UPDATE_API_URL=<url>`: QA; sustituye la URL de `releases/latest` por un mock
  local. Solo se permite HTTP en loopback si la URL de la API es local; en producción solo se
  aceptan URLs HTTPS de GitHub. `VIBEDLNA_RS_QA_UPDATE_AUTOCHECK=1` permite la comprobación
  automática al entrar en Opciones también en entorno QA (en capturas y QA normal se omite para
  que el estado inicial sea «Sin revisar todavía.»).
- `VIBEDLNA_RS_QA_CLIPBOARD_FILE=<archivo>`: QA; «Copiar dirección» escribe el texto en ese
  archivo en lugar del portapapeles real, para comprobar el comando sin alterar el del usuario.
- `VIBEDLNA_RS_QA_THEME_KEY=<subclave>`: QA; lee `AppsUseLightTheme` de esa subclave de `HKCU`
  en lugar de `Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`, para probar el
  tema del sistema en vivo sin tocar la preferencia real.
- `VIBEDLNA_RS_QA_NO_SSDP=1`: QA; no inicia el anuncio SSDP (HTTP sigue funcionando). Pensado
  para capturas y pruebas locales sin emitir tráfico multicast; el uso normal deja SSDP activo.
- `VIBEDLNA_RS_CACHE_DIR=<carpeta>`: QA; redirige la caché de miniaturas (y el índice
  `index.json`). `qa-capture.ps1` la usa para no tocar `%LOCALAPPDATA%` real.

Si hay alguna carpeta disponible y `autoStartServer` está activo, la app arranca el servidor
HTTP en `port` (8210 por defecto) y SSDP al abrirse, antes de mostrar la ventana. Si el
puerto está ocupado, el núcleo usa uno libre y la dirección mostrada en la UI refleja el
puerto real. El botón principal inicia o detiene el servidor; al cerrar la ventana se detiene
de forma ordenada.

La caché de miniaturas es **propia** de la app nativa (`VibeDLNA-rs`), con el mismo formato
de JPG e índice que WinForms pero sin compartir en vivo el `index.json` (dos procesos
escribiendo el mismo array podrían pisarse). No se importa la caché de WinForms; mover o
renombrar un medio reutiliza su JPG por contenido (SHA-256) la primera vez que el warmup lo
ve. `--data-dir` aísla también la caché; sin él, `VIBEDLNA_RS_DEV=1` usa `VibeDLNA-rs-dev`.

La **actividad de reproducción** (1.1.0) se guarda también en la carpeta de datos nativa, no
en la de WinForms: `seguir-viendo.json` (entradas del reproductor de VibeDLNA; 7 días,
≤95 % y máximo 50) y `reproductores.json` (clientes vistos; 30 días). Los nombres de archivo
y las claves son los mismos que en WinForms (`PlayerId`, `PlayerName`, `FilePath`, `Title`,
`Percent`, `PositionMs`, `DurationMs`, `UpdatedAt`; `Key`, `Kind`, `PlayerId`, `Name`,
`Model`, `DeviceName`, `Ip`, `LastSeen`), con las fechas en UTC ISO (`2027-01-15T08:01:09Z`)
en lugar del offset `+00:00` de .NET; son compatibles al leerlas con un parser ISO. No se
importan los JSON de WinForms ni se modifican: la app nativa empieza con su propia actividad.
Los archivos guardan IP, identificador/modelo del reproductor, rutas y títulos en **texto
claro** (privacidad: son datos de la red local, sin cifrado).

El **registro de actividad** de la app nativa es `VibeDLNA.log`, también en la carpeta de
datos nativa (nunca en la de WinForms). Cada mensaje del servidor y los mensajes propios de la
app se escriben como `yyyy-MM-dd HH:mm:ss  mensaje` (hora **local**, dos espacios; saltos LF
frente a CRLF de WinForms), en UTF-8 sin BOM, con `fs::write`/append y un mutex. Al alcanzar
1 MiB antes de una escritura se rota a `VibeDLNA.previous.log` sustituyendo al anterior; un
fallo de disco se ignora y nunca interrumpe la app. La ruta se enseña en la pantalla de
Actividad como `%APPDATA%\VibeDLNA-rs\VibeDLNA.log` (o `-dev`), salvo con `--data-dir`/
`VIBEDLNA_RS_DATA_DIR`, donde se muestra la ruta real. El archivo incluye sesiones anteriores;
la pantalla de Actividad solo muestra la sesión en memoria (máx. 500, más reciente primero) y
no lee el log. Como en WinForms, el registro contiene rutas, títulos e IP en texto claro.

El tema se guarda al pulsar «Cambiar tema»; `System` se resuelve al arrancar y se sigue en
vivo cada 2 s (mientras el ajuste guardado siga siendo `System`) leyendo
`HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`; los
cambios se aplican a la UI y se registran como «Tema del sistema: claro/oscuro.». Elegir un tema
explícito con el botón deja de seguir al sistema. No hay aún selector de `System` en la UI: el
botón alterna explícitamente entre claro y oscuro y solo se usa `System` si viene en
`settings.json` (importado o editado). En QA se puede redirigir la lectura con
`VIBEDLNA_RS_QA_THEME_KEY=<subclave>` para no tocar la preferencia real de Windows.

## 7. Toolchain, comandos y licencia

- Rust: `rustc 1.100.1`, toolchain `stable-x86_64-pc-windows-gnu`; objetivo
  `x86_64-pc-windows-gnu` (UCRT).
- WinLibs POSIX UCRT (GCC 16.2.0) se instaló con:
  `winget install --id BrechtSanders.WinLibs.POSIX.UCRT --exact --silent --accept-package-agreements --accept-source-agreements --disable-interactivity`.
  Aporta `gcc`, `dlltool`, `windres` y las DLLs de ejecución. **No está en el PATH
  persistente**: `rust/scripts/cargo.ps1` lo localiza y lo antepone para compilar y ejecutar.
- MSVC sigue descartado; no hay Build Tools de Visual Studio.
- Build y pruebas (desde `rust/`):

  ```powershell
  .\scripts\cargo.ps1 test --workspace
  .\scripts\cargo.ps1 test -p vibedlna-core --test dlna_server_http
  .\scripts\cargo.ps1 build -p vibedlna-app --release
  .\scripts\cargo.ps1 run -p vibedlna-app '--' --media "D:\Peliculas"
  # Prueba de humo SSDP real: abre UDP 1900 y anuncia en la LAN (ignorada por defecto).
  .\scripts\cargo.ps1 test -p vibedlna-core --test ssdp_runtime '--' --ignored --nocapture
  # Prueba real de miniatura Windows Shell (ignorada por defecto).
  .\scripts\cargo.ps1 test -p vibedlna-core --test shell_thumbnail '--' --ignored --nocapture
  # Pruebas reales de metadatos Shell: WAV y archivo opcional vía VIBEDLNA_TEST_MEDIA.
  .\scripts\cargo.ps1 test -p vibedlna-core --test shell_metadata '--' --ignored --nocapture
  ```

- El wrapper `scripts/cargo.ps1` no declara `param`, para que `-p`, `--release`, etc. lleguen
  íntegros a Cargo. PowerShell consume el separador `--` sin comillas; hay que escribirlo
  como `'--'` cuando se pasan argumentos propios de la app o del test.
- El icono «Emisora» y la información de versión se incrustan en el `.exe` mediante `windres`
  en `build.rs`; el recurso se genera en `OUT_DIR` desde `CARGO_PKG_VERSION` (FileVersion,
  ProductVersion y descripción «VibeDLNA nativo (Rust + Slint)»), así que no hay un `app.rc`
  estático que pueda quedarse atrás. Si `windres` no está en el PATH, la compilación sigue con
  un aviso y sin icono incrustado; `scripts/cargo.ps1` evita ese caso.
- **Runtime GNU**: el `.exe` release (16.351.744 bytes en la 0.1.1, con barra de título
  integrada y renderer software por defecto; añade `winhttp.dll` del sistema)
  enlaza estáticamente el runtime GNU y
  solo importa DLLs del sistema Windows (UCRT, `kernel32`, `user32`, `gdi32`, `dwmapi`,
  `dwrite`, `opengl32`, etc.), ninguna de MinGW. Se lanzó sin WinLibs en el PATH y permaneció
  activo; `objdump -p` confirmó las dependencias. La build debug se ejecuta con
  `scripts\cargo.ps1` (que antepone WinLibs). Falta probar el release en un Windows 10 limpio.
- **Renderer (ronda 18)**: la app usa por defecto el renderer **software** de Slint con el
  backend winit (`slint::BackendSelector`), no OpenGL/femtovg. En este equipo, las ventanas
  OpenGL de Slint (también una prueba mínima y la build release anterior) mostraban un OSD
  `NORMAL` en la esquina superior derecha ajeno a la app: era del driver/entorno gráfico. Con
  software no se usa OpenGL para dibujar y el OSD desaparece; el log de la app registra
  «Interfaz: renderer software activo (sin OpenGL).». `SLINT_BACKEND=winit-femtovg` sigue
  permitiendo forzar OpenGL si se necesita. El renderer software no depende de la GPU y las
  capturas de cliente se toman del framebuffer. `qa_render` admite `--width`/`--height`; con
  1080 × 690 se comprobó que el layout mínimo cabe. La presentación on-screen del renderer
  software se comprueba al usarlo en escritorio (QA trabaja offscreen).
- **QA de interfaz**: `scripts/qa-capture.ps1` lanza la ventana fuera de pantalla y la captura
  con `PrintWindow` (sirve para clics de tema/reescaneo y para la barra de título);
  `--features qa` añade `VIBEDLNA_RS_QA_SNAPSHOT` y el binario `qa_render`, que usa el backend
  de pruebas de Slint con rasterizador software para capturas sin ventana. Las capturas finales
  de `rust/screenshots/` se tomaron del framebuffer real de la app con la ventana fuera de
  pantalla, sin tocar `%APPDATA%` real y con `VIBEDLNA_RS_QA_NO_SSDP=1` (el servidor HTTP sí
  estaba activo). `qa-capture.ps1` también desactiva SSDP y su clic de reescaneo apunta al
  botón secundario (y = 192 con el layout actual, tras añadir la barra de navegación);
  además redirige la caché de miniaturas a
  `%TEMP%\vibedlna-qa\cache` para no tocar `%LOCALAPPDATA%` real.
- **Empaquetado y CI (rondas 12–13)**: `rust/scripts/package-release.ps1` produce en
  `artifacts/rust-release/` el ejecutable, `LEEME.txt`, `TERCEROS.txt`, los textos OFL,
  `VibeDLNA-rs-windows.zip` (+ `.sha256`), `VibeDLNA-rs-Setup-0.1.1.exe` (+ `.sha256`) y
  `SHA256SUMS.txt`. La firma Authenticode es opcional: `-SigningCertificateThumbprint` firma el
  `.exe` antes del ZIP y el instalador tras compilarlo (certificado con clave privada en
  `CurrentUser\My` o `LocalMachine\My`, SHA-256 y sello DigiCert);
  `-AllowUntrustedSigningCertificate` permite probar con un certificado autofirmado. Sin el
  parámetro, los artefactos quedan sin firmar (por defecto y en CI, que no tiene certificado).
  El instalador es Inno Setup 6.7.3 (instalado en ámbito de usuario en este
  equipo para probarlo), en español, con AppId `{C7E4B0F2-4D5A-4E8B-9A3C-1F6D2B7E9C44}`, carpeta
  `%LOCALAPPDATA%\Programs\VibeDLNA-rs` y grupo «VibeDLNA nativo» propios para convivir con
  WinForms. `.github/workflows/build-windows.yml` construye y publica WinForms y, desde la
  ronda 17, ignora los tags `v0.*`. `.github/workflows/rust-windows.yml` instala Rust GNU (con
  `rustfmt`) y WinLibs 16.2.0 con SHA-256 fijado (y caché), instala Inno Setup con Chocolatey,
  ejecuta `package-release.ps1` y sube los artefactos `VibeDLNA-rs-*`; no crea la release.
  Ambos workflows pasaron en Actions en `main` (runs 53020690636 y 53020690604) y el nativo
  volvió a pasar en el tag `v0.1.0` (run 53022552915); no hubo run de WinForms para ese tag.
- **Licencia (publicación v0.1.0)**: VibeDLNA se distribuye bajo **GPL-3.0-only**; el texto
  completo está en [`LICENSE`](LICENSE) (GNU GPL v3). Slint 1.19.1 se usa en su modalidad open
  source GPLv3 (Slint ofrece además royalty-free para apps de escritorio cerradas con
  atribución y comercial). El ZIP y el instalador nativos incluyen `LICENSE`, `LEEME.txt`,
  `TERCEROS.txt` y los textos OFL; el instalador muestra la licencia antes de instalar. La
  release v0.1.0 se publica sin certificado Authenticode. No es asesoramiento legal.
- Las fuentes Chivo están bajo SIL Open Font License; se incluyen `OFL-Chivo.txt` y
  `OFL-ChivoMono.txt` junto a ellas.

## 8. Verificación (acumulada hasta la fase 2 en curso)

- **Rust**: `.\scripts\cargo.ps1 fmt --all -- --check` correcto; `test --workspace` → **188
  superadas, 0 fallidas** (104 unitarias de `vibedlna-core` + 21 de integración HTTP + 63 de
  `vibedlna-app`) y **4 ignoradas** (SSDP real, miniatura Shell real y dos de metadatos
  Shell, ejecutadas aparte con `--ignored` y superadas; §10). `build -p vibedlna-app --release` correcto; `qa_render`
  (`--features qa`) compila. `target\release\vibedlna.exe` ocupa **16.351.744
  bytes** (ronda 18, barra de título integrada y renderer software), 30 DLLs del sistema y
  ninguna de MinGW; `--version` devuelve `vibedlna 0.1.1`; la build release se arrancó sin
  WinLibs en el PATH y permaneció activa, y `objdump -p` no muestra DLLs de MinGW.
  El icono del `.exe` se extrajo con `Icon.ExtractAssociatedIcon`; la ventana y la barra de
  tareas muestran Emisora, y la barra de título integrada lleva el símbolo Emisora.
- **Interacción real**, con la ventana fuera de pantalla y mensajes Win32:
  - Tema: el clic en «Cambiar tema» pasó la UI a claro y escribió `"theme": "light"` en
    `settings.json`; un arranque con tema claro importado se renderizó en claro. El tema de
    sistema se resuelve al arrancar. Con el botón enfocado tras el clic, un `Intro` enviado por
    mensaje Win32 lo devolvió a oscuro y guardó `"theme": "dark"`: la activación por teclado de
    `ActionButton` funciona en la ventana real (no se probó con teclado físico ni Tab/Espacio).
  - Reescaneo: se añadió `Nuevo clip.mp4` (1 MiB) después del primer escaneo y se pulsó
    «Reescanear»: 12 → 13 archivos, 6 → 7 videos, Películas 3 → 4 videos y 88,1 → 89,1 MB. El
    archivo de prueba se retiró después.
  - Servidor desde la ventana (build release, ventana fuera de pantalla, SSDP desactivado):
    con `autoStartServer: false` y tres carpetas, el puerto no respondía antes de pulsar; un
    clic real en **INICIAR SERVIDOR** levantó HTTP (`description.xml` 200 con el UDN
    configurado) y `Browse` devolvió 200 con `Peliculas | Musica | Series`; otro clic en
    **DETENER SERVIDOR** cerró el puerto; `WM_CLOSE` terminó la app limpiamente. La misma
    prueba sobre la build debug dio el mismo resultado. El autoarranque (sin clic) se probó
    sobre la build debug: `description.xml` 200, `Browse` 200 y liberación del puerto al
    cerrar. No se usó ventana visible ni se tocó `%APPDATA%` real.
  - Miniaturas reales (build debug, fuera de pantalla, SSDP desactivado, `--data-dir`
    aislado): un JPEG 640×360, un PNG 400×400 y un MP4 H.264/AAC de 1 s (generados para QA)
    produjeron tres JPG por Windows Shell en `<data-dir>\ThumbnailCache`; la descarga HTTP
    dio 200 `image/jpeg` con `Cache-Control` inmutable, `Content-Disposition` inline,
    `Last-Modified` y `HEAD` sin cuerpo; `Range` devolvió el JPG completo (200), un checksum
    inexistente 404, y Browse anunció los `albumArtURI` absolutos de las fotos. Los JPG
    descargados eran 320×180 válidos (Pillow); el de vídeo mostraba el patrón de barras. El
    índice `index.json` quedó en la carpeta aislada y el cierre fue limpio.
  - Auto-rescan (build debug, fuera de pantalla): con `autoScan: true`, añadir `dos.mp4` a
    una carpeta con `uno.mp4` pasó el Browse de `uno`/`UpdateID=1` a `dos | uno`/`UpdateID=2`
    sin pulsar nada, y siguió estable en 2 tras 900 ms (un solo rescan por el debounce de
    150 ms). Cierre limpio y puerto liberado.
  - Metadatos reales (build debug, fuera de pantalla, `--data-dir` aislado): el MP4 de QA
    (H.264/AAC mono, 1 s) quedó en el índice con `DurationTicks=10000000` y `Technical` =
    640×360, 205 056 bps, 30 000 mili-fps, FourCC `H264` y 1 canal; el Browse de `R:1`
    devolvió `duration="0:00:01.000"`, `resolution="640x360"`, `bitrate="25632"`,
    `nrAudioChannels="1"`, `dc:description` «H.264 · AAC 1.0» y `albumArtURI`; las fotos no
    llevaban atributos técnicos. La prueba real de Shell (WAV + MP4) y las de integración con
    probe falso están en §10.
  - Actividad real (ronda 5; build debug y **release final**, ventana fuera de pantalla,
    `--data-dir` aislado, SSDP desactivado): con el UA
    `VibeDLNA-Player/2.0 (Hisense 65A6; Living; id=4F1CA92E)`, un `Browse` de `R:0` y un
    `GET` con `Range: bytes=14000-28142` de `clip-real.mp4` (28 143 B) dieron 206 y 14 143
    bytes; al cerrar con `WM_CLOSE` (limpio, puerto libre) `seguir-viendo.json` contenía una
    entrada (`PlayerId=4f1ca92e`, `PlayerName=Hisense 65A6`, `Title=clip-real`,
    `Percent=49.7`, `PositionMs=497`, `DurationMs=1000`, ruta real y `UpdatedAt` UTC) y
    `reproductores.json` una (`Key=player|4f1ca92e`, `Kind=VibeDlnaPlayer`, `Name=VibeDLNA
    Player · Hisense 65A6`, `Model/DeviceName`, `Ip=127.0.0.1`, `LastSeen` UTC). Los dos JSON
    quedaron en `<data-dir>` y no en `%APPDATA%` real; el JSON usa UTF-8 correcto (el «·» se
    ve como `Â·` solo por la consola de PowerShell). El mismo resultado se obtuvo con el
    ejecutable final de `artifacts\rust-fase2\vibedlna.exe`. Evidencia:
    `%TEMP%\vibedlna-r5-activity-e2e.log` y `%TEMP%\vibedlna-r5-release-activity-e2e.log`.
  - Auto-rescan y espera de carpetas (ronda 6; build debug y **release final**, ventana fuera
    de pantalla, `--data-dir` aislado, SSDP desactivado, puerto 18216): con
    `autoStartServer: true` y una única carpeta configurada todavía inexistente, el servidor
    **no arrancó** (`description.xml` no respondía) y la app esperó; al crear la carpeta con
    `clip-real.mp4`, el servidor arrancó solo (HTTP 200), `Browse("0")` devolvió `USB` y su
    contenido `aparece`. Al retirar la carpeta, `Browse("0")` quedó vacío; al recrearla con
    `vuelve.mp4`, volvió `USB` con `vuelve` (sin reiniciar la app). Cierre con `WM_CLOSE`
    limpio y puerto libre. Evidencia: `%TEMP%\vibedlna-r6-folders-e2e.log` y
    `%TEMP%\vibedlna-r6-release-folders-e2e.log`. Regresiones superadas en debug: botones
    iniciar/detener (`app_r2_toggle.ps1`), actividad (`app_r5_activity.ps1`), auto-rescan por
  archivo nuevo (`app_r3_rescan.ps1`) y metadatos reales (`app_r4_metadata.ps1`); en release
  se repitió además el E2E de actividad (`vibedlna-r6-release-activity-e2e.log`).
  - **Actividad visible y `VibeDLNA.log` (ronda 7; QA build y release final)**:
    - E2E de release (`app_r7_log.ps1`, `--data-dir` aislado, puerto 18217, SSDP desactivado):
      se dejó un `VibeDLNA.log` previo de 1 584 000 bytes; al arrancar, el primer mensaje lo
      rotó a `VibeDLNA.previous.log` (1 584 000 bytes) y el log nuevo quedó con **8 líneas**
      (618 bytes) que cumplen `^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}  .+`: `App lista.`,
      `Iniciando el servidor con 1 carpeta(s)…`, `Servidor iniciado en …/description.xml.`,
      `VLC abrió …`, `Hisense 65A6 abrió …`, `Hisense 65A6 reproduce clip-real (360p H.264)`,
      `… pidió un rango fuera del archivo · clip-real.mp4 (416)` y `Servidor detenido.`. Los
      JSON de actividad quedaron en el mismo data dir; cierre limpio y puerto liberado. Log
      de evidencia: `%TEMP%\vibedlna-r7-release-log-e2e.log`.
    - Capturas de la QA build (framebuffer real, ventana fuera de pantalla): Inicio oscuro,
      claro y vacío regeneradas con la barra de navegación; Actividad y Reproductores en
      oscuro y claro con datos reales generados por HTTP (dos `Browse`, un `GET` con Range y
      un 416) y `VibeDLNA.log` real. En Actividad se ve el registro de 8 movimientos con
      horas locales, tipos coloreados y el contador; en Reproductores, Hisense «Viendo»,
      VLC «hace un momento» y «Seguir viendo» con 50 % y barra de avance.
    - Filtro por clic real Win32 sobre la píldora «Errores» (QA build, ventana offscreen):
      de 7 movimientos quedó 1 fila (Error 416), la píldora activa pasó a «Errores» y el
      contador a «1 DE 7». El campo de búsqueda recibe foco visible; el filtrado por texto
      está cubierto por pruebas unitarias (el tecleo automatizado con `WM_CHAR` no llegó a
      winit en este entorno, así que no se validó escritura real).
    - Con el servidor detenido (`autoStartServer:false`, copia del data dir de QA): la
      pantalla de Reproductores mostró «SERVIDOR DETENIDO · ÚLTIMOS DATOS GUARDADOS», los
      reproductores y «Seguir viendo» persistidos, sin nadie marcado como «Viendo» (captura
      temporal `test-reproductores-detenido-r7.png`).
    - Estrés de listas (15 reproductores y 14 entradas de «Seguir viendo»): filas compactas,
      barra de desplazamiento visible y contenido recortado por el panel; sin desbordes
      (captura temporal `test-scroll-r7.png`).
  - Regresiones sobre el release final: `app_r2_toggle.ps1` (con la coordenada nueva del
    botón), `app_r5_activity.ps1`, `app_r6_folders.ps1` y `app_r4_metadata.ps1`, superadas.
  - **Carpetas, Opciones y ajustes (ronda 8)**: E2E con la QA build y con el release final,
    ventana fuera de pantalla, `WM_CLOSE` limpio y puerto liberado. En release se partió de
    Inicio y se pulsó la pestaña CARPETAS como el usuario; después: apagar Imágenes →
    `shareImages=false`, `GetProtocolInfo` sin `image/` y `Fotos` con 0 hijos; quitar Fotos →
    `mediaFolders` solo con Películas, raíz DLNA solo `Peliculas` y log «Carpeta quitada»;
    apagar Música y luego intentar apagar Vídeo (rechazado por ser el último tipo, sin
    reinicio); apagar «Detectar cambios solo» → copiar `nuevo.mp4` no produjo reescaneo ni
    cambió `UpdateID` (1→1), aunque el archivo se ve al navegar porque el catálogo enumera en
    vivo igual que WinForms; reactivarlo → reinicio con escaneo, `UpdateID` 1→2 y log
    «Biblioteca DLNA actualizada.» al copiar `tarde.mp4`; apagar autoarranque → se guardó sin
    detener el servidor; `APLICAR` con el mismo nombre → sin cambio ni error; con
    `settings.json` bloqueado, un clic en Música falló al guardar, mostró el error en el log,
    no reinició ni cambió el disco, y tras liberar el bloqueo un clic guardó y reinició
    (la UI se había revertido correctamente). Logs:
    `%TEMP%\vibedlna-r8-release-settings-e2e.log` y `vibedlna-r8-settings-e2e.log`.
    El diálogo nativo de Añadir carpeta no se abrió en QA (es una ventana modal visible); su
    lógica de alta/duplicado está cubierta por pruebas unitarias.
  - **Paleta de comandos y teclado (ronda 9)**: E2E con la QA build y el release final,
    ventana fuera de pantalla y consola oculta, con clics Win32 y mensajes de teclado
    (`WM_KEYDOWN`/`WM_KEYUP`) sobre la ventana: el clic en el botón «Buscar o ejecutar» abrió
    la paleta y el clic en la fila «Detener servidor» paró el HTTP; **Ctrl+K** abrió la paleta,
    **PageDown + Intro** eligió «Iniciar servidor» y levantó el HTTP; clic en la paleta,
    **flecha abajo + Intro** eligió «Carpetas» y la página respondió (se quitó Fotos y la raíz
    DLNA quedó solo con Películas); **Escape** cerró la paleta y dejó el foco en la pestaña
    activa, de modo que tres **flechas derecha** llevaron a Opciones y el interruptor de
    autoarranque cambió (restaurado después); con la paleta abierta, **teclear «detener»** en
    el buscador filtró el catálogo y **Intro** detuvo el servidor; el clic fuera de la tarjeta
    cerró la paleta sin ejecutar nada. Cierre limpio y puerto libre. Logs:
    `%TEMP%\vibedlna-r9-palette-e2e.log` y `vibedlna-r9-release-palette-e2e.log`.
    En la QA build se capturaron además la paleta con catálogo completo, filtrada (`car` → 2 de
    9 comandos) y sin resultados (`zzz`), y una captura de Actividad con el filtro «Servidor»
    activado tras pulsar «Todo» y tres flechas derecha, con las filas ya compactas.
  - **Tareas de Windows (ronda 10)**: E2E con la QA build y el release final, ventana
    offscreen, consola oculta, puertos 18220–18222 y registro redirigido a una clave de prueba
    (`VIBEDLNA_RS_STARTUP_KEY`). **Instancia única**: con `--data-dir` compartido, la segunda
    instancia arrancada con `--minimized` salió con código 0 sin tocar la primera (HTTP
    activo); al cerrar la primera se liberó el puerto y una tercera instancia arrancó normal.
    **Inicio con Windows**: clic real en OPCIONES y en el interruptor «Abrir con Windows» →
    `settings.json` con `startWithWindows=true` y valor `"<exe>" --minimized` en
    `VibeDLNA-rs` de la clave de prueba; tras reiniciar, el registro mandaba (un clic apagó el
    interruptor) y el valor se borró. La clave real `VibeDLNA-rs` y el valor `VibeDLNA` de
    WinForms permanecieron intactos. **Bandeja** (`VIBEDLNA_RS_QA_TRAY=1`): con el cierre a
    bandeja activo, `WM_CLOSE` ocultó la ventana, el proceso siguió vivo, el HTTP siguió
    respondiendo y el log registró «La app quedó en el área de notificación.»; con
    `--minimized` la app arrancó sin ventana visible, viva y sirviendo; con
    `minimizeToTray=false` y bandeja presente, `WM_CLOSE` terminó con código 0, HTTP abajo y
    puerto libre. **Energía**: con `keepAwake=true`, un `Browse` + `GET` con Range y UA de
    VibeDLNA Player (206) activó la protección («PC despierto mientras hay alguien viendo.»);
    detener el servidor la liberó («El PC vuelve a seguir el plan de energía.»); el
    interruptor de Opciones pasó `keepAwake` a `false`. Logs de release:
    `%TEMP%\vibedlna-rust-qa\vibedlna-r10-release-app_r10_startup.log`,
    `..._tray.log` y `..._keepawake.log`; el arranque en QA quedó en
    `%TEMP%\vibedlna-r10-startup-e2e.log` (bandeja y energía en QA se validaron por consola).
    En QA se repitieron las mismas pruebas y las regresiones de release: paleta/teclado,
    Carpetas/Opciones y log/rotación, botones, metadatos, actividad y espera de carpetas.
  - **Actualizador y portapapeles (ronda 11)**: E2E con la QA build y el **release final**
    (copia aislada dentro de `D:\VibeDLNA-QA`, nunca el artefacto), ventana offscreen y
    consola oculta. Se sirvió una release sintética `v0.2.0` desde un mock Python en
    127.0.0.1:18311 con un **redirect 302** hasta el ZIP y un asset WinForms no compatible
    primero, para comprobar la selección. En QA: la paleta `app.updates` mostró «hay v0.2.0
    disponible»; `server.copy` escribió en el archivo aislado exactamente
    `http://192.168.3.222:8210/description.xml`; «Buscar ahora» y luego «Actualizar»
    descargaron siguiendo el redirect, verificaron tamaño/SHA-256, extrajeron el ZIP, lanzaron
    el PowerShell oculto, reemplazaron el ejecutable de prueba por un binario GUI inocuo de
    20 480 bytes y este se **relanzó** (marca `restarted`), con el puerto libre y la carpeta
    temporal `%TEMP%\VibeDLNA-rs-Update` limpia. La consulta **real** por HTTPS a la API de
    GitHub devolvió `v1.1.1`, detectó que no hay asset nativo y mostró «Hay v1.1.1, pero no
    contiene un paquete compatible.» sin ofrecer instalar; un 404 del mock mostró «No hay una
    release publicada». En el release final se activó la **auto-comprobación** al abrir
    Opciones (con `VIBEDLNA_RS_QA_UPDATE_AUTOCHECK=1`), se instaló el mismo mock y, desde la
    paleta del release, `app.updates` consultó GitHub real y `server.copy` copió la URL exacta.
    El portapapeles real no se tocó: la copia se desvió a archivo. Logs:
    `%TEMP%\vibedlna-rust-qa\vibedlna-r11-qa-updates.log` y
    `...\vibedlna-r11-release-updates.log`. Regresiones sobre el release final: paleta
    actualizada a 11 comandos, tareas de Windows, log/rotación, botones, metadatos, actividad,
    espera de carpetas y Carpetas/Opciones, todas superadas.
  - **Empaquetado, instalador y CI (ronda 12)**: `package-release.ps1` ejecutó formato, 188
    pruebas y build release; comprobó que `--version` y `VersionInfo` (FileVersion 0.1.0,
    ProductVersion 0.1.0, descripción «VibeDLNA nativo (Rust + Slint)») coinciden con
    `Cargo.toml`; generó el ZIP (8 181 287 bytes; SHA-256
    `8d1d4b9b8bba9ddbd277e7fff45735debe225fa8c4ddda50d3296769c8f70ba4`), el instalador
    `VibeDLNA-rs-Setup-0.1.0.exe` (7 857 050 bytes; SHA-256
    `31350190612cc88522a8ab10721cbc9a5bd3ac46d98173444d5b558d1282d865`) y `SHA256SUMS.txt`;
    todos los hashes se recalcularon y coinciden. Rechazó `-Version 9.9.9` al no coincidir con
    Cargo. **Portable**: el ZIP contiene exe, `LEEME.txt`, `TERCEROS.txt`, ambos textos OFL; al
    extraerlo se ejecutó `vibedlna.exe` en offscreen y sirvió HTTP 200, con cierre limpio.
    **Instalador**: instalación silenciosa en `D:\VibeDLNA-QA\installed-app`; se verificaron
    archivos y hash, alta en Desinstalar (`VibeDLNA nativo 0.1.0`, AppId
    `{C7E4B0F2-...}_is1`), accesos directos del menú Inicio, ejecución del instalado con HTTP
    200 y cierre limpio; la desinstalación silenciosa quitó archivos, accesos y registro. El
    WinForms instalado (`%LOCALAPPDATA%\Programs\VibeDLNA`), su entrada de desinstalación y el
    valor Run `VibeDLNA` quedaron intactos. **Autoactualización con el ZIP real**: se sirvió el
    ZIP empaquetado como release v0.2.0 con redirect 302 y SHA-256 reales; una copia del release
    se actualizó, el script reemplazó el `.exe` y relanzó el **release real** (PID 30292 → 15384)
    en offscreen (`left = -4000`), con HTTP activo, log duplicado de arranque/servidor, mtime
    nuevo, carpeta temporal limpia y cierre ordenado del proceso relanzado. **CI**: YAML válido,
    `WINLIBS_URL` responde 200 y su SHA-256 coincide con el `digest` de la API; no se ejecutó en
    Actions. Logs: `%TEMP%\vibedlna-r12-package-final.log`,
    `vibedlna-r12-packaging-e2e.log` y `vibedlna-r12-selfupdate-e2e.log`.
  - **Fallos del actualizador y firma (ronda 13)**: con una copia del release y un mock dinámico
    se probaron 8 escenarios: tag inválido, HTTP 500 de la API y JSON inválido → estado de error
    sin salir; SHA-256 incorrecto, tamaño incorrecto, ZIP sin `vibedlna.exe`, ZIP no válido y HTTP
    500 del asset → mensaje específico o genérico, app viva y sirviendo, sin relanzamiento,
    ejecutable de prueba intacto (hash y mtime) y carpeta temporal limpia. La firma Authenticode
    opcional se probó con un certificado autofirmado temporal: `.exe` e instalador firmados con
    SHA-256 y sello DigiCert, y el `.exe` dentro del ZIP también firmado; la cadena quedó como no
    confiable (esperado en autofirmado), el certificado se eliminó y los artefactos finales se
    reconstruyeron sin firmar. Logs: `%TEMP%\vibedlna-r13-updater-failures.log`,
    `vibedlna-r13-signing-test.log` y `vibedlna-r13-package-final.log`.
  - **Tema del sistema y barras (ronda 14)**: con 15 reproductores y 14 entradas de «Seguir
    viendo», capturas antes/después del arrastre con ratón de los dos pulgares de Reproductores
    mostraron las listas desplazadas (de «Sala 13» a «Sala 6» arriba) y los pulgares al final.
    Tema: con `theme=system` y `VIBEDLNA_RS_QA_THEME_KEY=Software\VibeDLNA-QA-ThemeTests`,
    `AppsUseLightTheme` 0→1 cambió la captura de oscura a clara sin reiniciar y registró «Tema
    del sistema: claro.»; 1→0 volvió a oscuro («Tema del sistema: oscuro.»); al pulsar «Cambiar
    tema» se guardó `theme=light` y los cambios posteriores de la clave de prueba ya no
    alteraron el log ni el tema. La preferencia real de Windows no se tocó (mismo valor antes y
    después) y la clave de prueba se borró. Logs: `%TEMP%\vibedlna-rust-qa\vibedlna-r14-scroll-e2e.log`
    y `vibedlna-r14-theme-e2e.log`; capturas de QA `r14-scroll-{before,after}.png`,
    `r14-theme-baseline-dark.png` y `r14-theme-after-light.png`. El release se reconstruyó y se
    repitieron empaquetado, instalador y autoactualización con el ZIP nuevo; log
    `vibedlna-r14-package.log` y `vibedlna-r14-packaging-e2e.log`/`vibedlna-r14-selfupdate-e2e.log`.
  - **Tab / Mayús+Tab y foco (ronda 15)**: en la ventana real con `app_r15_keyboard.ps1` y
    `VIBEDLNA_RS_STARTUP_KEY` redirigida:
    - Tab + Espacio sobre «Cambiar tema»: oscuro→claro; Tab, Mayús+Tab y Espacio devolvieron a
      oscuro (el recorrido inverso vuelve al control anterior).
    - Mayús+Tab desde sin foco: 1.er interruptor (mantener despierto) → `keepAwake=true`; 2.º
      (cerrar a bandeja) → `minimizeToTray=false`; 3.º (abrir con Windows) →
      `startWithWindows=true` y valor `"<exe>" --minimized` en la clave de prueba; 4.º (Buscar
      ahora) → log «Comprobando actualizaciones en GitHub…» y error de red con API inalcanzable;
      5.º (Compartir al abrir) → `autoStartServer=false`.
    - Tab ×11 + Espacio alcanzó «Compartir al abrir la app» y lo apagó.
    - Capturas de foco: `r15-focus-theme.png` (anillo crema en «CAMBIAR TEMA») y
      `r15-focus-toggle.png` (anillo en el interruptor de autoarranque).
    - Clave de registro de prueba eliminada; la Run real quedó intacta. Log
      `vibedlna-r15-keyboard-e2e.log`. Sin cambios de código, artefactos ni capturas estáticas.
  - Importación WinForms de extremo a extremo: con `APPDATA` simulado, el primer arranque creó
    `VibeDLNA-rs\settings.json` con el UUID `0f8fad5b-...` y `theme`/`deviceName` importados, y
    el `settings.json` heredado quedó byte a byte intacto. Se detectó un fallo real con BOM
    UTF-8 que se corrigió y quedó cubierto por pruebas. Las capturas finales de biblioteca
    muestran «configuración importada de WinForms» y el nombre «VibeDLNA - Salón».
  - Estado vacío: con un `APPDATA` sin configuración se creó una nueva, con conteos en 0 y el
    mensaje de `--media`.
  - Tras la revisión independiente se corrigió y probó: paridad de normalización con WinForms
    (prefijos `Carpeta/Folder DLNA`, `shareVideos` si los tres tipos están apagados,
    `MediaFolder` al principio si falta, deduplicación); persistencia del UUID reparado y
    guardado atómico, incluido el caso de un JSON nativo **sin** campo `uuid`; raíz sin permiso
    de listado marcada como `SIN ACCESO`; archivos con
    atributo reparse (OneDrive) contados y solo enlaces/directorios reparse omitidos;
    deduplicación de `--media` repetido; y el snapshot de QA aparta la ventana aunque no se pase
    la variable de off-screen.
- **Accesibilidad y layout**: se calcularon contrastes WCAG de los tokens; fallos detectados
  (`SIGUIENTE` —hoy `EN CURSO`— a 3,03:1 en claro, rótulos sobre naranja con opacidad a 3,45–3,97:1, foco del
  botón principal a 2,22:1) se corrigieron con `Theme.danger` para texto de estado, tinta al
  100 % sobre naranja, foco de 2 px y token `focus-action` crema. El texto funcional subió a
  11 px (solo la insignia de versión queda a 10 px). `qa_render --width 1080 --height 690`
  renderizó el layout mínimo sin desbordes.
- **WinForms**: en la pasada de marca de este mismo día, `dotnet build -c Debug` → 0 avisos / 0
  errores, `dotnet test -c Release` → 118 superadas, icono del `.exe`, ventana y barra de
  título verificados con captura real. No se volvió a tocar C# después.
- **Capturas**: `rust/screenshots/` contiene **catorce** imágenes: Inicio oscuro, claro y vacío
  (`fase-2-biblioteca-oscuro/claro.png`, `fase-2-sin-carpetas.png`), el recorte de la barra de
  título (`fase-2-ventana-titulo.png`), Carpetas y Opciones en oscuro y claro
  (`fase-3-carpetas-oscuro/claro.png`, `fase-3-opciones-oscuro/claro.png`) y
  Actividad/Reproductores en oscuro y claro (`fase-3-actividad-oscuro/claro.png`,
  `fase-3-reproductores-oscuro/claro.png`) y la **paleta de comandos** en oscuro y claro
  (`fase-3-paleta-oscuro/claro.png`). En la **ronda 15** no se regeneraron capturas; el anillo de
  foco se verificó con capturas de QA (`r15-focus-theme.png`, `r15-focus-toggle.png`). En la
  **ronda 11** se regeneraron Inicio, Opciones y la
  paleta (sección ACTUALIZACIONES, 11 comandos, alto dinámico); en la **ronda 12** se
  regeneraron Inicio (paso 5 «Quedan PC limpio, firma y publicación») y Opciones (nota de
  Acerca de con instalador y empaquetado hechos); la paleta sigue de la ronda 11; en la ronda
  14 no se regeneraron capturas (el pulgar en reposo conserva tamaño y posición). El resto
  viene de la ronda 9 (botón «Buscar o ejecutar · Ctrl K» en la barra y filas compactas de
  Actividad). Carpetas y
  Opciones usan la biblioteca real de QA; Actividad/Reproductores, la misma actividad HTTP
  real: dos `Browse`, un `GET` con Range y un 416 (más una modificación de mtime para provocar
  el auto-rescan). Todas son del framebuffer
  real de la app (backend winit) con ventana fuera de
  pantalla, sin OSD. La configuración y biblioteca de QA se montaron en `D:\VibeDLNA-QA`
  (borrado tras capturar), la caché se redirigió con `VIBEDLNA_RS_CACHE_DIR` y las rutas
  visibles no incluyen usuario ni equipo; el estado vacío usa el nombre de QA «Salon». El
  recorte de título se rehízo en la ronda 2 con `PrintWindow` sobre «VibeDLNA — Fase 2» y
  sigue vigente. No se usaron datos personales ni `%APPDATA%` real.
- **Revisión independiente**: un revisor separado (solo lectura, sin abrir ventanas) emitió
  veredicto inicial `fix` con seis hallazgos materiales y varios menores; se corrigieron los
  seis (normalización/importación, raíz sin permiso, reparse de archivos, contraste/foco,
  persistencia y guardado atómico del UUID, y alcance del QA off-screen) más los menores de
  privacidad de capturas, comentario de DLLs y deduplicación de `--media`. Las correcciones se
  verificaron con las pruebas y capturas de esta misma pasada.
- **No verificado en esta pasada**: teclado físico y lector de pantalla (la paleta, sus flechas,
  PageDown, Intro, Escape, la escritura con teclado, las flechas en pestañas y en píldoras, la
  restauración de foco y, en la ronda 15, Tab/Mayús+Tab con Espacio/Intro sobre el botón de
  tema, los interruptores de Opciones y el botón de actualizaciones se validaron con mensajes
  Win32 sobre la ventana real; el anillo de foco se capturó; Tab dentro de la paleta se atrapa
  por diseño; no se usó teclado físico ni lector), el
  diálogo nativo `IFileOpenDialog` (compila y usa COM STA; no se abrió en QA para no mostrar
  una ventana modal) ni la escritura real del nombre en «Nombre en la TV» (el cambio se cubre
  con `normalize_device_name`; el tecleo con `WM_CHAR` no llega a winit en este entorno y
  `APLICAR` se probó con el nombre sin cambios), un ACL real de Windows que deniegue listar la raíz (sí se prueba la clasificación del error y
  el camino de código), renderer software en una ventana visible en el escritorio (sí en
  ventana offscreen, con el log de renderer software), arrastre y redimensionado de la barra
  integrada con ratón físico y doble clic para maximizar (no implementado), TV/reproductor Android,
  Windows 10/PC limpio, un certificado de
  firma Authenticode de confianza (mecanismo y sello probados con autofirmado), la interfaz
  interactiva del instalador ni la ruta del actualizador que lanza `VibeDLNA-rs-Setup-*.exe`
  (sí la instalación/desinstalación silenciosa, la reinstalación silenciosa con la app en
  marcha —cierra la app, actualiza y no la relanza— y el relanzamiento tras actualizar), una actualización
  real desde una release posterior a la 0.1.1 (sí la 0.1.0→0.1.1 con el actualizador real de
  GitHub, la consulta real a la API, el ZIP empaquetado real con redirect 302 y la
  autoactualización completa con mock) y la ruta del actualizador que lanza
  `VibeDLNA-rs-Setup-*.exe`; las acciones del menú de
  bandeja (Mostrar, Iniciar/Detener servidor, Salir) y el clic izquierdo sobre el icono no se
  probaron interactivamente (sí la creación de la bandeja, el cierre a bandeja, el arranque
  con `--minimized`, la salida limpia y que no aparezca ningún error de bandeja); el aviso
  modal `MessageBoxW` de instancia duplicada no se mostró en QA (se lanzó la segunda con
  `--minimized`, que lo silencia por diseño); el inicio con Windows se probó con una clave
  de registro redirigida y no se escribió la clave Run real (se comprobó que el valor real de
  Rust y el de WinForms quedaran intactos); la protección de energía se verificó por la API
  y su registro, sin medir la suspensión real del equipo; miniaturas de los 29
  formatos y códecs (sí BMP, JPEG, PNG y MP4 en este equipo; el audio y los formatos sin
  handler del Shell quedan sin artwork, como en WinForms); metadatos técnicos de los 29
  formatos (sí WAV PCM estéreo y MP4 H.264/AAC mono en este equipo; no se probó audio con
  bitrate en `System.Video.TotalBitrate` ni códecs distintos de H.264/AAC); auto-rescan en
  SMB/red **real** (el sondeo se prueba con `force_polling` sobre una carpeta local y la
  detección de rutas UNC/`GetDriveTypeW` por vectores; no se probó contra un recurso SMB
  montado) ni en raíces reparse; la escritura real en el buscador de Actividad (el filtrado
  por texto sí está probado en lógica; en la paleta sí se tecleó con mensajes Win32); el
  recuento de miniaturas y los metadatos en la UI; el tema del sistema en vivo con la preferencia
  real de Windows (se probó con una clave redirigida); el arrastre táctil o clic en la pista de
  la barra y en listas distintas de Reproductores (Actividad y Carpetas usan el mismo componente);
  el portapapeles real (la copia se desvió a archivo en QA; la API Win32 está compilada); que el puntero al
  pasar por una fila mueva la selección (solo el clic ejecuta); y la actividad con
  un reproductor Android/TV real (sí con UA de
  Player simulado en HTTP y E2E). No hay commit, push, tag ni release.

## 9. Riesgos y pendientes

- **Compatibilidad real con VibeDLNA Player / TV**: el servidor Rust ya existe en el núcleo y
  está conectado a la app, pasa pruebas HTTP y una prueba de humo SSDP y se probó de extremo a
  extremo en local, pero **no se ha probado con el reproductor Android ni con una TV**. La fase 2 no puede darse por cerrada sin probar
  descubrimiento, navegación, reproducción, seek y reanudación en la misma red.
- **Miniaturas y caché**: el proveedor real depende de los handlers de miniaturas de Windows
  instalados; si no hay miniatura, el medio sigue navegable sin `albumArtURI` (igual que
  WinForms). No se probaron todos los códecs/formatos ni un PNG con transparencia real; el
  proveedor descarta el alfa (las miniaturas JPEG son opacas). La caché propia no se comparte
  con WinForms y no tiene política de purga; un JPG huérfano permanece en disco y se reutiliza
  si vuelve el mismo contenido. Una parada del servidor espera a que terminen las operaciones
  de Shell en curso; un proveedor colgado podría retrasar el cierre (no hay timeout).
- **Metadatos técnicos**: dependen de los property handlers del Shell; si un formato no los
  expone, sus atributos se omiten (igual que WinForms). Solo se probaron WAV PCM y MP4
  H.264/AAC en este equipo; códecs como HEVC/VP9/AV1/AC3/DTS/TrueHD se cubren con vectores
  puros, no con archivos reales. Se lee `System.Video.TotalBitrate` también para audio (no
  `System.Audio.Bitrate`, paridad con WinForms), así que un audio sin esa propiedad puede
  quedarse sin `res@bitrate`; un PCM WAV no tiene nombre de códec y no emite
  `dc:description`. Un archivo que conserva tamaño y mtime no se vuelve a medir; lo medido
  como desconocido no se reintenta salvo cambio de contenido. La duración se guarda en ticks
  y se trunca a ms al emitir; un valor mayor que `long.MaxValue` se trata como desconocido.
  La UI aún no muestra estos datos y los metadatos solo aparecen tras el calentamiento.
- **Actividad y privacidad**: `seguir-viendo.json` y `reproductores.json` guardan IP,
  identificador/modelo/nombre del reproductor, rutas y títulos en **texto claro**, sin cifrado;
  se retienen 7 y 30 días y no se importan los JSON de WinForms. `ViewingActivity` escribe en
  disco de forma síncrona dentro de su mutex y en el hilo HTTP (paridad con WinForms): cada
  GET de vídeo del Player puede añadir latencia de escritura, y las escrituras de
  «seguir viendo» ocurren en cada rango. `stop()` no espera a peticiones de cliente en vuelo,
  así que un registro tardío puede perderse tras el volcado; el reloj es el del sistema si no
  se inyecta (`activity_clock`). Las fechas usan UTC `Z` (WinForms `+00:00`) y los nombres de
  campo son compatibles.
- **Pantallas, Carpetas/Opciones y `VibeDLNA.log`**: la sesión de 500 líneas vive
  solo en memoria (no se carga el log al arrancar, igual que WinForms) y el archivo crece sin
  límite total (actual + un anterior de hasta 1 MiB); guarda rutas, títulos e IP en texto
  claro y los saltos son LF (WinForms CRLF). Cada mensaje del servidor escribe el archivo de
  forma síncrona en el hilo que lo emite, con un mutex; un disco lento puede retrasar ese
  aviso, aunque el fallo de escritura no interrumpe nada. Cada registro encola un refresco de
  la UI por `invoke_from_event_loop` (puede haber ráfagas). La búsqueda solo mira el mensaje,
  sin distinguir mayúsculas y **sin plegar acentos** (paridad); las flechas entre píldoras sí
  están implementadas (ronda 9); la barra de desplazamiento se arrastra con el ratón y acepta
  rueda (ronda 14), además de la rueda/arrastre sobre el contenido. Con el servidor detenido,
  Reproductores relee los JSON cada 2 s mientras está
  visible (`load_saved_snapshot`, sin escribir): un cambio externo se refleja en el siguiente
  refresco, a diferencia de la instancia `_idleViewing` de WinForms. Los mensajes propios de
  la app son un subconjunto de los de WinForms (no hay toasts globales); desde la ronda 8
  incluyen «Carpeta agregada/quitada» y los avisos de guardado, desde la ronda 10 los avisos
  de bandeja y energía, y desde la ronda 11 los de actualizaciones y copia de dirección.
- **Carpetas y Opciones (ronda 8)**: el selector nativo (`IFileOpenDialog` con
  `FOS_PICKFOLDERS`) bloquea el hilo de UI mientras está abierto, como cualquier modal; no se
  probó con rutas UNC/largas, cancelación real ni teclado y no se abrió en QA para no mostrar
  una ventana visible. La escritura de `settings.json` es atómica (temporal + renombrado),
  pero puede fallar si otro proceso lo mantiene abierto sin compartir borrado (se reprodujo en
  QA con un lector que no compartía `FILE_SHARE_DELETE`); la app revierte el estado en
  memoria, conserva el archivo anterior y avisa, pero no reintenta. Cada cambio de carpeta,
  tipo, auto-rescan o nombre recrea el servidor (parada + arranque + vigilantes), con el coste
  que eso supone; el autoarranque solo se guarda. Con `--media`, la pantalla muestra las
  carpetas guardadas y una nota de que el override manda en la sesión, pero los botones
  QUITAR/AÑADIR pueden editar la lista guardada sin cambiar lo que sirve el servidor hasta el
  siguiente arranque. El nombre se valida en lógica y por `APLICAR` con el mismo valor; no se
  tecleó con teclado físico. No hay edición de puerto ni de tema del sistema en esta pantalla.
- **Auto-rescan**: `FindFirstChangeNotificationW` no informa de cambios en la propia raíz
  vigilada ni es fiable en recursos de red. Rust lo cubre con un supervisor: las raíces
  locales se comprueban cada 500 ms (aparición/ausencia y rearme nativo; si el hilo nativo
  muere se avisa y se pasa a sondeo) y las de red (UNC o unidad `DRIVE_REMOTE`) se sondean
  cada **10 s** con una huella de rutas, tamaños y mtimes. Límites: un cambio en red puede
  tardar hasta 10 s en avisar; cada sondeo recorre el árbol (coste en recursos SMB grandes);
  un cambio que va y vuelve entre dos sondeos no se ve; los enlaces/puntos de unión se omiten;
  la detección de unidad remota se hace al crear el vigilante (no se reevalúa si cambia la
  asignación); el arranque del servidor espera a la línea base de sondeo (puede notarse con un
  recurso de red lento); y **no se validó contra un SMB/UNC real**. El debounce de 150 ms y el
  reintento tras throttle son una mejora consciente frente al `FileSystemWatcher` de WinForms.
  La espera de carpetas de la app consulta `is_dir()` cada segundo en el bucle de interfaz;
  con una ruta UNC caída puede bloquear la UI hasta el timeout de Windows (mismo riesgo que
  la comprobación al arrancar y en el botón, como en WinForms). El interruptor «Detectar
  cambios solo» ya está en Carpetas (ronda 8) y recrea el vigilante y el servidor al
  cambiarlo. Apagado, un archivo nuevo se ve al navegar porque el catálogo enumera las
  carpetas en vivo (igual que WinForms), pero no se reescanea ni cambia `UpdateID` ni el
  recuento. Un rescan reconstruye la `DlnaLibrary` y relanza un conteo de videos; en
  bibliotecas muy grandes o copias continuas conviene vigilar el coste.
- **Licencia de Slint** y licencia final del repositorio.
- **Empaquetado, instalador y CI (rondas 12–17)**: el ZIP y el instalador se generan con
  `package-release.ps1` y se probaron en este equipo (instalación/desinstalación silenciosa en
  `D:\VibeDLNA-QA`, accesos directos, ejecución portable/instalada, autoactualización con el
  ZIP real y, en la ronda 16, reinstalación silenciosa con la app en marcha). En la ronda 17 el
  instalador incorpora la página de licencia y el archivo `LICENSE`; se comprobó que la
  instalación silenciosa deja `LICENSE` con su hash. El instalador no se firmó y no se probó su
  interfaz interactiva ni la ruta del actualizador que lanza `VibeDLNA-rs-Setup-*.exe`. Usa
  AppId, carpeta (`%LOCALAPPDATA%\Programs\VibeDLNA-rs`) y grupo de inicio propios para
  convivir con WinForms; el corte definitivo a un único instalador se decidirá al cerrar la
  paridad. La **release v0.1.0 se publicó el 31-12-2026** bajo GPL-3.0-only y sin firmar, con
  todos los archivos de `artifacts/rust-release` (incluido `LICENSE`). Los tags `v0.*` disparan
  `rust-windows.yml` y los `v1.*` (y superiores) `build-windows.yml`; el workflow de Rust se
  ejecuta en Actions al publicar. Windows 10/PC limpio sigue sin probarse; la build debug
  requiere WinLibs en el PATH (`scripts\cargo.ps1`).
- **Firma Authenticode (ronda 13)**: `package-release.ps1 -SigningCertificateThumbprint` firma el
  `.exe` (antes del ZIP) y el instalador (después de ISCC) con SHA-256 y sello DigiCert,
  buscando el certificado en `CurrentUser\My` o `LocalMachine\My`. Se probó con un certificado
  autofirmado temporal (`-AllowUntrustedSigningCertificate`): firmas y sello presentes en ambos
  y en el exe del ZIP, cadena no confiable como es esperable; el certificado se eliminó y el
  paquete final se reconstruyó sin firmar. Falta un certificado de code signing real y su
  gestión como secreto en CI; por defecto el empaquetado y el workflow no firman.
- **Tareas de Windows (ronda 10)**: la instancia única usa un mutex con nombre derivado de la
  carpeta de datos (`Local\VibeDLNA-rs-<hash>`): dos instancias con datos distintos pueden
  convivir (cada una en su puerto), pero dos con los mismos datos no. La segunda instancia
  sale con código 0; el `MessageBoxW` de aviso solo se muestra fuera de QA/desarrollo y sin
  `--minimized`, y no se probó visualmente. La bandeja es un `SystemTrayIcon` de Slint
  (envuelve `Shell_NotifyIcon` nativo; la feature `system-tray` añade también `muda`,
  `softbuffer` y `arboard` a la compilación). En uso normal el icono está siempre presente; en
  QA se omite salvo `VIBEDLNA_RS_QA_TRAY=1`, y `VIBEDLNA_RS_NO_TRAY=1` lo desactiva. El menú
  (Mostrar / Iniciar-Detener servidor / Salir) y el clic izquierdo están cableados a las
  mismas acciones que la ventana, pero **no se pulsaron interactivamente en QA** (el icono de
  la bandeja no se automatiza en estas pruebas). El estado del menú se sincroniza cada 250 ms
  desde `AppData.server_active`; si la UI se bloquea, el menú puede retardarse. Cerrar a
  bandeja solo funciona si la bandeja se creó y `minimizeToTray` está activo; si falla la
  creación de la bandeja, cerrar termina la app. `--minimized` solo oculta si además
  `startMinimized`, `minimizeToTray` y bandeja están activos. El inicio con Windows usa un
  valor propio `VibeDLNA-rs` en `HKCU\...\Run` (no lee ni borra el `VibeDLNA` de WinForms ni
  el legado `FolderDlnaServer`); al arrancar, el registro manda sobre el JSON y, si está
  activo, se refresca la ruta del ejecutable. Solo se sincroniza al arrancar y al pulsar el
  interruptor, no en cada guardado como WinForms. En QA y desarrollo se usan claves de prueba
  (`VIBEDLNA_RS_STARTUP_KEY`, `Software\VibeDLNA-QA\Run`, `Software\VibeDLNA-rs-dev\Run`), de
  modo que la clave Run real no se toca; un fallo de registro revierte el interruptor. La
  protección de energía usa `SetThreadExecutionState` en el hilo de interfaz, solo si el
  ajuste está activo y `watching_now` no está vacío; se revisa en el temporizador de 2 s (hasta
  ~2 s de retardo), pide también away mode y no impide que el usuario suspenda al terminar;
  no se midió la suspensión real del equipo. Si la API falla, se registra y se reintenta en el
  siguiente ciclo. El cierre asíncrono de la ventana y los reinicios rápidos siguen siendo un
  riesgo conocido; el cierre a bandeja y `--minimized` se probaron en offscreen con procesos
  reales y salida limpia.
- **Doble app durante la transición**: la ventana Rust ya abre HTTP/SSDP desde el puerto 8210.
  WinForms y Rust no deben ejecutarse a la vez en el mismo puerto: el segundo usaría un
  puerto alternativo (y podría duplicar anuncios SSDP). WinForms sigue siendo el servidor
  operativo hasta que Rust pase las pruebas de contrato y la prueba con el reproductor; para
  QA se usa un puerto alternativo y SSDP desactivado.
- **Datos**: la importación es unidireccional. Si se cambian carpetas en WinForms después de
  la primera ejecución Rust, no se reflejan automáticamente. El corte definitivo de datos y
  del instalador se decidirá en la fase 5.
- **OSD `NORMAL` y renderer (ronda 18)**: resuelto en la app usando el renderer software por
  defecto. El OSD `NORMAL` de las ventanas OpenGL de este equipo era del driver/entorno
  gráfico, no de la app; con software no se dibuja. La presentación on-screen del renderer
  software se comprueba al usarlo en escritorio (QA trabaja offscreen; el renderer software ya
  se había verificado con capturas del framebuffer).
- **Teclado y accesibilidad**: Intro está comprobado con mensajes Win32 sobre el botón
  enfocado; Ctrl+K, flechas, PageUp/PageDown, Intro, Escape, tecleo en la paleta, flechas en
  pestañas y píldoras y, desde la ronda 15, Tab/Mayús+Tab por la ventana (tema, interruptores
  de Opciones, botón Buscar ahora y vuelta atrás; Espacio/Intro activan) se validaron con
  mensajes Win32 (no teclado físico); el anillo de foco se capturó en el botón de tema y en un
  interruptor. Faltan teclado físico y lector de pantalla. El código declara roles accesibles,
  foco visible y atajos en botones, interruptores y filas de la paleta.
- **Paleta de comandos (ronda 9; catálogo de 11 desde la ronda 11)**: el catálogo ya cubre
  los 11 comandos de WinForms. La normalización de búsqueda cubre acentos latinos y marcas
  combinables habituales, no todo Unicode; la búsqueda solo mira título, palabras clave y
  grupo. El puntero al pasar por una fila no mueve la selección (solo el clic ejecuta);
  Tab/Mayús+Tab se aceptan sin efecto para mantener la paleta modal, pero no se probó con
  lector de pantalla. La tarjeta mide 640 px y calcula su alto con el contenido: las 11
  filas caben a 1080×690; no tiene desplazamiento interno (si el catálogo crece más, habrá
  que añadirlo). El estado de fondo (temporizadores, servidor) sigue vivo mientras la paleta
  está abierta; al cerrarla el foco vuelve a la pestaña activa, no necesariamente al control
  anterior. Los títulos dependen del estado al abrir/refrescar; un cambio de estado ajeno
  mientras la paleta está abierta no actualiza el catálogo hasta la siguiente interacción.
  «Copiar dirección» no muestra un toast global como WinForms: si Opciones está visible
  actualiza su nota y siempre escribe el resultado en el registro.
- **Actualizador y portapapeles (ronda 11)**: la consulta usa WinHTTP con redirecciones
  automáticas y TLS del sistema; en producción solo se aceptan URLs HTTPS de GitHub en la URL
  inicial del asset (las redirecciones las sigue WinHTTP, igual que el `HttpClient` de
  WinForms). Los assets nativos se distinguen por nombre (`VibeDLNA-rs-windows.zip`,
  `VibeDLNA-rs-Setup-*.exe`, `vibedlna.exe`); las releases actuales de WinForms no son
  compatibles por diseño. El ZIP propio admite deflate/almacenado y **no ZIP64**, con límites
  de 256 MiB por entrada y 512 MiB extraídos; el instalador `.exe` se probó por separado
  (instalación silenciosa), pero la ruta del actualizador que lo lanza no se ha probado. La
  descarga y el reemplazo se probaron con un mock local (incluido redirect 302), primero con
  un ejecutable GUI inocuo y después con el **ZIP empaquetado real**, que relanzó el release
  en offscreen; sigue sin probarse una release nativa publicada en GitHub. El script PowerShell se lanza oculto,
  espera hasta 90 s, reintenta la copia 30 veces y no conserva argumentos de arranque (igual
  que WinForms). La carpeta temporal se limpia; si el reemplazo falla, el proceso original ya
  salió y el script no relanza nada (igual que WinForms). El portapapeles usa
  `OpenClipboard`/`SetClipboardData` CF_UNICODETEXT con reintentos; en QA se desvía a archivo,
  así que la copia real al portapapeles del usuario no se probó. La auto-comprobación se omite
  en QA salvo bandera; en producción ocurre al entrar por primera vez en Opciones.
- **Tema del sistema y barra de desplazamiento (ronda 14)**: el tema se refresca cada 2 s solo
  si el ajuste guardado es `System` (hasta ~2 s de retardo; si falla la lectura se usa oscuro);
  no hay selector de `System` en la UI y el botón «Cambiar tema» fija un tema explícito que
  detiene la sincronización. El E2E usó `VIBEDLNA_RS_QA_THEME_KEY`; la preferencia real de
  Windows no se cambió. La barra tiene 12 px de área sensible y pulgar de 3 px; se probó el
  arrastre con ratón en los dos paneles de Reproductores y la rueda sobre ella; no se probó
  arrastre táctil, clic en la pista para saltar, ni el arrastre en Actividad/Carpetas (mismo
  componente). Las capturas estáticas no cambiaron.

## 10. Fase 2 en curso y fase 3 iniciada: servidor, actividad visible, registro y pantallas

**Hecho en la ronda 7:** la actividad deja de ser solo backend. Se añaden `app_log.rs`
(`VibeDLNA.log` con hora local y rotación a 1 MiB) y `vibedlna-app/src/activity.rs` (sesión de
500 líneas, clasificación, filtros, notificación a la UI). Todos los mensajes del servidor y
los mensajes propios de la app pasan por `ActivitySink`; la ventana nativa estrena barra de
navegación con **Inicio**, **Reproductores** y **Actividad**, y las dos pantallas nuevas
muestran datos reales: el registro de la sesión con filtros/búsqueda y los reproductores
vistos + «seguir viendo» (en vivo o desde los JSON guardados con el servidor detenido). Las
capturas se regeneran y se añaden cuatro nuevas. La UI no usa `std-widgets`: listas con
`Flickable` y barra propia. El release se reconstruye.

**Hecho en la ronda 16:** se cierra el hueco de **reinstalación silenciosa con la app en marcha**:
el instalador termina en ~2,6 s, cierra el proceso anterior, reemplaza el ejecutable y no lo
relanza; la desinstalación posterior limpia archivos y carpeta. Sin cambios de código ni de
artefactos; se repiten empaquetado, autoactualización, tema en vivo y teclado, y se crea
`ESTADO_MIGRACION_RUST.md` con el estado y los pendientes externos. Quedan la interfaz
interactiva del instalador, la ruta del actualizador que lanza el instalador, Windows 10/PC
limpio, Actions, certificado real, licencia y publicación.

**Hecho en la ronda 15:** se verifica la **navegación con Tab y Mayús+Tab** que Slint ya
incorpora en la ventana. Con mensajes Win32 sobre la ventana real, Tab llega al botón de tema
y lo activa con Espacio; Tab + Mayús+Tab vuelve a él; Mayús+Tab desde sin foco recorre los
interruptores de Opciones (mantener despierto, cerrar a bandeja, abrir con Windows, Buscar
ahora y compartir al abrir) activándolos con Espacio; Tab ×11 alcanza «Compartir al abrir». El
anillo de foco se captura en el botón de tema y en un interruptor. La clave Run se redirigió a
una clave de prueba. Sin cambios de código ni de artefactos; las 14 capturas estáticas no
cambian. Quedan pendientes el teclado físico y el lector de pantalla.

**Hecho en la ronda 14:** se cierran dos huecos de interfaz. `ScrollThumb` gana arrastre con
el ratón (área sensible de 12 px, pulgar de 3 px, `content-y` bidireccional con el `Flickable`)
y rueda sobre la barra; las cuatro listas usan el componente. Si `settings.theme` es `System`,
el temporizador de 2 s llama a `refresh_system_theme` y aplica en vivo el tema claro/oscuro de
Windows (`platform::system_prefers_dark`, con override de QA `VIBEDLNA_RS_QA_THEME_KEY`),
registrando «Tema del sistema: claro/oscuro.»; un tema explícito deja de seguir al sistema. Se
verifica con E2E de arrastre (capturas antes/después) y de tema (capturas oscuro→claro e ida y
vuelta, parada al elegir tema explícito). Sin cambios en las pruebas unitarias (188) ni en las
capturas estáticas; el release y el paquete se reconstruyen y se repiten instalación y
autoactualización.

**Hecho en la ronda 13:** se endurece el actualizador y se prepara la firma. Una batería E2E de
8 escenarios comprueba que los fallos de comprobación y de instalación (tag inválido, HTTP 500
de API/asset, JSON inválido, SHA-256 o tamaño incorrectos, ZIP sin ejecutable y ZIP no válido)
dejan mensajes adecuados, la app viva y el ejecutable intacto, sin restos temporales.
`package-release.ps1` gana firma Authenticode opcional (`-SigningCertificateThumbprint`,
SHA-256 + sello DigiCert) para el `.exe` y el instalador, probada con un certificado
autofirmado temporal; los artefactos finales siguen sin firmar. No hay cambios de UI ni
pruebas unitarias nuevas (188).

**Hecho en la ronda 12:** arranca la **fase 5**. `build.rs` genera el recurso de icono/versión
desde `Cargo.toml` (sin `app.rc` estático y con la descripción «VibeDLNA nativo (Rust +
Slint)»). `rust/scripts/package-release.ps1` valida la versión, ejecuta formato/pruebas/build
release, produce `VibeDLNA-rs-windows.zip` con `LEEME.txt`, `TERCEROS.txt` y textos OFL, hashes
y `SHA256SUMS.txt`, y compila el instalador Inno Setup en español (`installer/VibeDLNA-rs.iss`,
AppId y carpeta propios). Se instala y desinstala en silencio, se ejecuta portable e instalado,
y la autoactualización funciona con el ZIP real (relanzando el release en offscreen). Se añade
`.github/workflows/rust-windows.yml` (Rust GNU + WinLibs + Inno Setup; solo sube artefactos, no
publica). Inicio y Opciones actualizan sus textos y se regeneran sus capturas. El WinForms
instalado quedó intacto. No se añadieron pruebas unitarias nuevas: la suite sigue en 188.

**Hecho en la ronda 11:** el **actualizador de GitHub** y el **portapapeles** completan la
fase 4 y la paridad de la paleta. `updater.rs` consulta `releases/latest` con WinHTTP nativo
(sin crates HTTP/TLS), elige solo assets nativos, verifica tamaño/SHA-256, extrae un ZIP con
CRC y deflate propios y lanza un PowerShell oculto que reemplaza el ejecutable y relanza.
Opciones estrena la sección **ACTUALIZACIONES** (estado, `Buscar ahora`/`Actualizar`,
auto-comprobación al entrar por primera vez) y la paleta pasa a **11 comandos** con «Copiar
dirección» (portapapeles Win32) y «Buscar actualizaciones». Se añaden 11 pruebas (188 en
total), se reconstruye el release y se regeneran Inicio, Opciones y paleta en ambos temas.

**Hecho en la ronda 10:** arrancan las **tareas de Windows**. `platform.rs` suma instancia
única por carpeta de datos (mutex `Local\VibeDLNA-rs-<hash>`), inicio con Windows en
`HKCU\...\Run` con valor propio `VibeDLNA-rs`, aviso de instancia duplicada y protección de
energía con `SetThreadExecutionState`. `VibeTray` (Slint `SystemTrayIcon`) muestra icono,
tooltip y menú Mostrar / Iniciar-Detener servidor / Salir; un `on_close_requested` oculta la
ventana a la bandeja si así está configurado y deja salir limpiamente en caso contrario.
`--minimized` arranca oculto si la bandeja y los ajustes lo permiten. Opciones estrena la
tarjeta **WINDOWS** con «Abrir con Windows», «Cerrar la ventana la deja en la bandeja» y
«Evitar que el PC se suspenda mientras alguien ve algo»; Inicio actualiza el paso 5 a «Quedan
actualizador e instalador». Se añaden 6 pruebas (177 en total), el release se reconstruye y se
regeneran las capturas de Inicio y Opciones. El actualizador y el instalador siguen pendientes.

**Hecho en la ronda 9:** la interfaz suma la **paleta de comandos** (botón «Buscar o ejecutar
· Ctrl K» en la barra de navegación y atajo global **Ctrl+K**): catálogo de 9 comandos con
títulos según el estado real, búsqueda en minúsculas y sin acentos (port de `CommandSearch`),
flechas/PageUp/PageDown/Intro/Esc, clic en fila, clic fuera y foco de vuelta a la pestaña
activa. Se añaden `command_catalog`, `filter_commands`, `palette_rows` y compañía en
`view_model.rs` (6 pruebas nuevas), el estado y los callbacks en `main.rs` (incluida la
ejecución de los mismos comandos que los botones) y los componentes `CommandTrigger`,
`PaletteRowView` y `CommandPaletteOverlay` en `app.slint`, con `search.svg`. Las pestañas se
recorren con flechas/Inicio/Fin y las píldoras de Actividad también; las filas de Actividad ya
no se estiran con pocos resultados. Se añade QA `VIBEDLNA_RS_QA_PALETTE`/`_QUERY`. Las
capturas pasan a 14 y el release se reconstruye. No se añadieron aún «Copiar dirección» ni
«Buscar actualizaciones».

**Hecho en la ronda 8:** la fase 3 suma las pantallas de **Carpetas** y **Opciones** y la
gestión real de ajustes. **Carpetas** lista las carpetas con el estado del último escaneo,
permite añadir con el diálogo nativo del Shell (`IFileOpenDialog`), quitar, activar o
desactivar Video/Música/Imágenes (sin apagar el último tipo) y encender o apagar el
auto-rescan. **Opciones** edita el nombre en la TV y el autoarranque y muestra la dirección
real y la carpeta de datos. Cada cambio se guarda en `settings.json`; los que el servidor fija
al arrancar lo recrean si está activo, y si el guardado falla se revierte el estado en
memoria y se conserva el archivo anterior. Se añaden `folder_picker.rs`, la validación de
nombre y las filas de carpetas en `view_model.rs`, y el mapeo de QA 3/4. Se regeneran las
capturas (doce en total) y el release se reconstruye. Siguen sin probarse el diálogo nativo en
QA ni el tecleo real del nombre; SMB y TV siguen pendientes.

**Hecho en la ronda 6:** el auto-rescan deja de depender solo de la notificación nativa por
raíz existente. `watcher.rs` pasa a tener un supervisor que vigila **todas** las raíces
configuradas (también las ausentes), rearma la notificación nativa cuando una raíz vuelve,
avisa de apariciones/desapariciones y usa **sondeo periódico** para raíces de red o cuando la
notificación nativa falla. `DlnaServer` arma el vigilante y toma su línea base antes del
escaneo inicial, de modo que un cambio durante el arranque no se pierde. La app espera las
carpetas configuradas que aún no existen y autoarranca el servidor en cuanto aparece alguna,
como WinForms 1.1.1. La UI no cambió en esa ronda; las capturas de la ronda 5 siguieron
vigentes hasta regenerarse en la ronda 7. El release
se reconstruye.

**Hecho en la ronda 5:** sobre el servidor, las miniaturas, el auto-rescan y los metadatos de
las rondas anteriores se añade la **actividad de reproducción (1.1.0)**: identifica al cliente
por `User-Agent` e IP, deduce «viendo ahora», «seguir viendo» y reproductores vistos a partir
de los rangos HTTP, emite las frases del registro y persiste `seguir-viendo.json` y
`reproductores.json` en la carpeta de datos nativa. El clasificador `ActivityLog` (tipos,
  filtros y sesión de 500 líneas) queda portado en el núcleo; la pantalla de Actividad, la de
  Reproductores y `VibeDLNA.log` llegaron en la ronda 7. `DlnaServer::activity_snapshot()`
  expone la actividad a la UI. El paso 3 del panel y las capturas se actualizan y el release se
reconstruye. La app WinForms continúa siendo la que se usa para servir a la TV hasta la
paridad.

**Ronda 4:** se añadieron los **metadatos técnicos** que WinForms lee del Shell (duración,
resolución, bitrate, canales y códecs), persistidos en el índice y publicados en el DIDL.

Módulos nuevos:

- `client_identity.rs`: `ClientKind` (`Unknown`, `VibeDlnaPlayer`, `Vlc`, `Kodi`), parser del
  `User-Agent` (Player anclado `VibeDLNA-Player/<versión> (<modelo>; <nombre>; id=<8 hex>)` con
  id en minúsculas; VLC/Kodi por prefijo sin distinguir mayúsculas; resto por IP), nombre corto
  y largo, id abreviado y clave estable (`player|<id>` o `<Kind>|<IP>`).
- `viewing.rs`: réplica de `ViewingActivity` + `ViewingRules`: `measure` (porcentaje y posición
  desde el rango y la duración), `prune_continue_watching` (7 días, ≤95 %, 50), `prune_players`
  (30 días), frases de apertura/reproducción/416, estado «viendo ahora» (15 s), agrupación de
  mensajes (60 s deslizantes), `KnownPlayer`, JSON atómicos e inyección de reloj y carpeta.
- `activity_log.rs`: `ActivityKind` (Play/Nav/Sys/Err), `ActivityFilter`, clasificación por
  frase, filtro por tipo y texto, etiquetas y registro de sesión de 500 entradas (más reciente
  primero).
- `app_log.rs`: `AppLog` (escritura `yyyy-MM-dd HH:mm:ss  mensaje` con `GetLocalTime`,
  append, rotación a `VibeDLNA.previous.log` al llegar a 1 MiB, errores silenciosos),
  `LocalTimestamp` y `local_now`; `matches_filter` en `activity_log` permite reutilizar el
  filtro con entradas de sesión de la app. `viewing::load_saved_snapshot` lee los JSON sin
  escribirlos.
- `catalog.rs`: vista DLNA de la biblioteca — resolución de `0`, `R:`, `D:` y `F:`, claves
  numéricas heredadas, hijos ordenados (carpetas y luego archivos), `childCount`, contención
  léxica de rutas contra `..` y rutas absolutas, filtros por tipo, conteo de videos y resumen
  de la raíz (`N carpetas · M videos`).
- `dlna_xml.rs`: `description.xml`, los dos SCPD, DIDL-Lite, respuestas y fallos SOAP, formato
  de duración, `Content-Disposition`, `sourceProtocolInfo` y escape XML.
- `http.rs`: lectura HTTP/1.1 con límites de 64 KiB de cabeceras y 1 MiB de cuerpo, escritura
  de respuestas con `Connection: close`, `Date`/`Last-Modified` RFC 1123, parser de `Range`
  fiel a `DlnaServer.ParseRange` (`bytes=a-b`, abiertos, sufijos, múltiples → primero,
  inválidos → 200, insatisfactorios → 416).
- `ssdp.rs`: NOTIFY `alive` inicial y cada 60 s, `byebye` al detener, M-SEARCH (`ssdp:all` o
  ST concreto), socket UDP multicast real con `SO_REUSEADDR`, `239.255.255.250:1900`, TTL 4.
- `media_description.rs`: `MediaTechnicalInfo`, `MediaProbe` inyectable y traducción pura a
  los textos/atributos del contrato (resolución, bitrate en bytes/s, canales, tablas de
  códecs de vídeo y audio, FourCC, subtipos WAVE/KS, `dc:description` y etiqueta de calidad).
- `thumbnail.rs`: caché por SHA-256 del contenido (`<sha256>.jpg` + `index.json`), índice
  atómico, deduplicación por checksum, `invalidate()`, lectura sin generar para el DIDL,
  `ThumbnailProvider` y `MediaProbe` inyectables, y medición de duración/técnicos dentro de
  `get_or_create` (con `DurationTicks`/`Technical` en cada entrada).
- `warmup.rs`: recorrido recursivo de medios compartidos (omite tipos no compartidos,
  enlaces y directorios reparse), dos hilos de trabajo, aviso único por archivo fallido y
  parada ordenada; `is_finished()` y `stop()`.
- `windows_thumbnail.rs`: proveedor real Windows Shell (`IShellItemImageFactory` a 640×360
  con `THUMBNAILONLY|BIGGERSIZEOK`), GDI → RGB, recorte centrado 16:9, reescalado bicúbico a
  320×180 y JPEG calidad 86; libera HBITMAP/HDC/COM en todos los caminos.
- `windows_media.rs`: proveedor real de metadatos: un `IPropertyStore` por archivo
  (`SHGetPropertyStoreFromParsingName`), lectura estricta de `VT_UI4`/`VT_UI8`/`VT_LPWSTR`
  de las PKEY `System.Media.Duration`, `System.Video.*` y `System.Audio.*`, limpieza de
  `PROPVARIANT` y COM en todos los caminos; nunca entra en pánico.
- `watcher.rs`: `ChangeWatcher` con un hilo supervisor y, por raíz local existente, un hilo con
  `FindFirstChangeNotificationW` (recursivo) y debounce de 150 ms. Línea base síncrona
  (presencia, huella de sondeo y armado nativo) antes de lanzar el supervisor. Sondeo cada
  10 s para raíces UNC o unidades `DRIVE_REMOTE` y como reserva si el hilo nativo muere
  (`snapshot_tree`: rutas, tipo, tamaño y mtime; omite enlaces y puntos de unión). El
  supervisor comprueba cada 500 ms las raíces locales, avisa de apariciones/ausencias y
  rearma. `WatcherOptions`/`start_with_options` permiten acortar intervalos y forzar sondeo en
  pruebas.
- `dlna_server.rs`: listener TCP en `0.0.0.0` (puerto pedido, con fallback a libre y aviso),
  rutas y despacho, hilo por conexión, ContentDirectory y ConnectionManager, streaming de
  medios con Range/HEAD, `/thumbnail/<sha256>.jpg`, `OPTIONS`, `SUBSCRIBE`/`UNSUBSCRIBE`,
  landing page, `rescan()` con `SystemUpdateID` (que invalida la caché y relanza el
  calentamiento), conteo de videos en segundo plano, arranque/parada de watchers y warmup, y
  los ganchos de actividad (Browse, 416 y GET de medios) con `activity_snapshot()`. El
  vigilante se crea antes del escaneo inicial (con la biblioteca aún vacía), la línea base se
  toma de forma síncrona, los cambios durante el escaneo quedan encolados hasta publicar la
  biblioteca y el hilo HTTP se lanza después del escaneo inicial.
  SSDP se puede desactivar para pruebas; en la app está activo por defecto y solo QA lo
  desactiva con `VIBEDLNA_RS_QA_NO_SSDP=1`.

Superficie portada, alineada con `DlnaServer.cs`:

- **Rutas**: `/` (landing HTML), `/description.xml` y `/rootDesc.xml`,
  `/ContentDirectory/scpd.xml`, `/ConnectionManager/scpd.xml`,
  `/ContentDirectory/control`, `/ConnectionManager/control`, `/media/<id>/<nombre>` (el nombre
  es decorativo), `/thumbnail/<sha256>.jpg` (solo JPG ya presentes en la caché), `OPTIONS`,
  `SUBSCRIBE`/`UNSUBSCRIBE` globales y 404 `Not found` para el resto.
- **ContentDirectory**: `Browse` (`BrowseDirectChildren`/`BrowseMetadata`, paginación
  `StartingIndex`/`RequestedCount`, incluida la paginación de metadata), `GetSystemUpdateID`,
  `GetSearchCapabilities` (`""`), `GetSortCapabilities` (`dc:title`). Acción desconocida →
  HTTP 200 + SOAP Fault 401; XML inválido o cualquier error de objeto → HTTP 500 + SOAP Fault
  501, como en WinForms. `SOAPACTION` tiene prioridad y, si falta, la acción se deduce del
  cuerpo.
- **ConnectionManager**: `GetProtocolInfo` (23 MIME únicos con todo activo; 9/8/6 por tipo,
  en el orden de `MediaTypes`), `GetCurrentConnectionIDs`, `GetCurrentConnectionInfo` y fault
  401 para acción desconocida.
- **Medios**: `GET`/`HEAD`, 200/206/416, `Accept-Ranges`, `Content-Range`,
  `Content-Disposition` con nombre ASCII + UTF-8, `Last-Modified`, `transferMode.dlna.org:
  Streaming`, `contentFeatures.dlna.org: DLNA.ORG_OP=01;DLNA.ORG_FLAGS=0170…`. Los errores de
  `/media/` y `/thumbnail/` devuelven 404 `text/plain`.
- **Miniaturas HTTP**: `GET`/`HEAD` `/thumbnail/<64 hex>.jpg` (acepta mayúsculas y `.JPG`,
  ignora query y `Range`), 200 `image/jpeg`, `Cache-Control: public, max-age=31536000,
  immutable`, `Content-Disposition: inline; filename="thumbnail.jpg"`, `Last-Modified` RFC
  1123, sin `ETag`/`Accept-Ranges`/`Content-Range`. Un checksum inválido, JPG ausente o vacío
  devuelve 404 `text/plain` con cuerpo `Not found`.
- **DIDL-Lite**: contenedores con `id`, `parentID`, `restricted="1"`, `searchable="0"`,
  `childCount`, título y clase; ítems con título sin extensión, clase, `res@protocolInfo/size`
  y URL escapada; `dc:description` de la raíz; `upnp:albumArtURI` absoluto
  `http://<ip>:<puerto>/thumbnail/<sha256>.jpg` solo si el índice está vigente y el JPG existe
  (en cualquier ítem, también imágenes); en `res`, y en este orden, `duration="H:MM:SS.mmm"`,
  `resolution="Ancho x Alto"`, `bitrate="bytes/s"` y `nrAudioChannels="N"`; tras `</res>`,
  `dc:description` con los códecs («H.264 · AAC 1.0», «HEVC · E-AC3 5.1»…). Cada atributo se
  omite si el Shell no dio el dato; las imágenes no llevan atributos técnicos.

**Actividad de reproducción (1.1.0, ronda 5).** Réplica de `ClientIdentity.cs`,
`ViewingRules.cs`, `ViewingActivity.cs` y `ActivityLog.cs`:

- **Cliente**: el `User-Agent` del reproductor de VibeDLNA
  (`VibeDLNA-Player/<versión> (<modelo>; <nombre>; id=<8 hex>)`) se reconoce de forma anclada y
  sensible a mayúsculas, con el id pasado a minúsculas; VLC y Kodi por prefijo (sin distinguir
  mayúsculas); cualquier otro o un UA vacío es «Desconocido» y se nombra por su IP. El nombre
  corto (`name()`, usado en las frases y en `PlayerName`/`Name` de «seguir viendo») es el
  modelo o nombre del Player, «VLC», «Kodi» o la IP; el largo (`display_name()`, guardado en
  `reproductores.json`) es «VibeDLNA Player · <modelo o nombre>», «VLC <versión>», «Kodi
  <versión>» o «Reproductor en <IP>». La clave es `player|<id>` o `<Kind>|<IP>`.
- **Modelo**: `ContinueWatchingEntry {PlayerId, PlayerName, FilePath, Title, Percent,
  PositionMs, DurationMs, UpdatedAt}`, `KnownPlayer {Key, Kind, PlayerId, Name, Model,
  DeviceName, Ip, LastSeen}`, `WatchingNow {ClientName, ClientKey, ClientDisplayName,
  FilePath, Title, PositionMs, DurationMs, Percent, LastSeen}` y `ActivitySnapshot
  {watching_now, continue_watching, known_players}` (JSON en PascalCase; fechas UTC ISO).
- **Reglas** (idénticas a WinForms): un reproductor «está viendo» si pidió un rango válido de
  ese vídeo en los últimos **15 s**; posición = inicio/tamaño × duración (redondeo ties-even al
  tick y truncado a milisegundos) y porcentaje = inicio/tamaño × 100 (el guardado, redondeado
  a un decimal). «Seguir viendo» solo guarda al Player
  de VibeDLNA, una entrada por id y archivo (la última posición), descarta >95 % o >7 días y
  conserva como máximo 50 (la más reciente primero). Reproductores vistos: 30 días de
  retención. Los mensajes de un mismo archivo y reproductor se agrupan durante **60 s
  deslizantes** desde el último aviso. Frases: «<nombre> reproduce <título>» (con
  «(<calidad>)» si se conoce, p. ej. «(1080p HEVC)»), «<nombre> abrió <carpeta> (<devueltos>
  de <total>)» y «<nombre> pidió un rango fuera del archivo · <archivo> (416)».
- **Ganchos HTTP**: toda acción de `ContentDirectory` con XML válido anota al cliente y, solo
  si es `BrowseDirectChildren`, `StartingIndex=0` y la carpeta no es la raíz, registra «abrió»
  con los elementos devueltos y el total (como WinForms). Un rango insatisfactorio (416)
  registra la frase antes de responder. Un **GET de vídeo** que se sirve actualiza «viendo
  ahora», «seguir viendo» (solo Player) y el grupo de mensajes usando la duración/técnicos ya
  cacheados (`try_get_cached_*`, sin abrir ni medir el archivo); HEAD, audio, imágenes,
  miniaturas y el resto de peticiones de medio solo anotan al cliente en `reproductores`. No
  registran nada ConnectionManager, description/SCPD/landing, miniaturas, 404, XML inválido,
  OPTIONS ni SUBSCRIBE.
- **Persistencia**: `seguir-viendo.json` y `reproductores.json` en la **carpeta de datos
  nativa** (`%APPDATA%\VibeDLNA-rs`, `VibeDLNA-rs-dev` o `--data-dir`; nunca en
  `%APPDATA%\VibeDLNA`), escritura atómica (`.tmp` + rename), fechas UTC RFC 3339 con `Z`,
  tolerancia a archivos corruptos (se ignoran y se regeneran). «Seguir viendo» se escribe en
  cada actualización; los reproductores se guardan al aparecer uno nuevo, como mucho cada
  30 s si solo cambia su última visita, y en `flush()` al parar el servidor. Sin carpeta de
  datos (`activity_dir=None`, pruebas/embebido) la actividad vive solo en memoria. No se
  importan los JSON de WinForms ni se escriben en su carpeta.
- **API y app**: `DlnaConfig` añade `activity_dir` y `activity_clock` (reloj inyectable para
  pruebas); `viewing` vive en `ServerState`; `DlnaServer::activity_snapshot()` y
  `viewing_activity()` exponen el estado; `stop()` vuelca los reproductores pendientes. La
  app pasa `store.dir()` como carpeta de actividad; en la ronda 5 mantenía un registro en
  memoria (`message_log`), y desde la ronda 7 `ActivityLog` está cableado a la UI y
  `VibeDLNA.log` se escribe (ver «Actividad visible» más arriba).
- **Divergencias conscientes**: fechas propias en UTC `Z` (WinForms usa offset `+00:00`),
  escritura síncrona dentro del mutex y en el hilo HTTP (paridad con WinForms; puede añadir
  latencia a cada GET de vídeo del Player), `stop()` no espera a peticiones de cliente en
  vuelo (un registro tardío puede perderse tras el volcado), y el hook de carpeta omite la
  frase si `get_metadata` no encuentra la ruta. El contrato DLNA no exige que el Player lea
  estos JSON.

**Auto-rescan robusto y espera de carpetas (ronda 6).**

- **Vigilante**: `ChangeWatcher::start` recibe todas las raíces configuradas, existan o no.
  La preparación es **síncrona**: calcula la presencia, toma la huella de sondeo de cada raíz
  en modo sondeo y arma el hilo nativo (`FindFirstChangeNotificationW`, recursivo, 150 ms de
  calma) de cada raíz local existente. Después lanza un supervisor que cada 500 ms comprueba
  las raíces locales y cada 10 s sondea las de red. En las locales detecta aparición
  (arma + avisa), desaparición (para el hilo, avisa y limpia) y reaparición; si el hilo
  nativo termina mientras la raíz sigue existiendo, avisa y pasa esa raíz a sondeo. En las de
  red (UNC o `GetDriveTypeW == DRIVE_REMOTE`) el sondeo compara una huella de rutas, tipo,
  tamaño y mtime, sin abrir archivos y omitiendo enlaces/puntos de unión; también detecta
  presencia/ausencia. La huella usa `DefaultHasher` del proceso (solo se compara consigo
  misma).
- **Arranque sin carrera**: `DlnaServer::start` crea el estado con una biblioteca vacía,
  arma el vigilante con su línea base, hace el escaneo inicial, lanza el conteo de vídeos,
  arranca el hilo HTTP, el calentamiento y SSDP. Los avisos que llegan durante el escaneo
  inicial esperan (sondeo de 10 ms sobre `initializing`) y provocan un `rescan_state` cuando
  la biblioteca ya está publicada; así un archivo copiado durante el arranque no se pierde.
  El hilo HTTP no acepta peticiones hasta que la biblioteca inicial está lista.
- **App**: `should_wait_for_folders(auto_start, folders)` es verdadero si el autoarranque
  está activo, hay carpetas configuradas y ninguna existe. En ese caso `main.rs` arranca un
  `slint::Timer` repetido cada segundo; cuando `folders_can_start` pasa a verdadero, inicia el
  servidor y lanza un escaneo con anuncio usando `start_server_with_ui`, el mismo camino que
  el botón principal. Detener el servidor a mano cancela la espera; si la app ya tenía
  servidor con otras carpetas, la raíz que aparece la incorpora el rescan del vigilante sin
  reiniciar. Mientras espera, la UI mantiene el estado de escaneo existente
  (`CARPETAS SIN ACCESO` / `Sin carpetas disponibles…`), sin pantalla nueva.
- **Divergencias con WinForms**: WinForms comprueba cada 5 s y reinicia el servidor cuando
  aparecen todas las carpetas que faltaban; Rust comprueba cada 1 s y, con el servidor
  activo, amplía la biblioteca mediante un rescan sin reiniciar; con el servidor parado por
  el usuario no arranca solo. Rust añade sondeo para red y reserva, y rearma la notificación
  nativa; WinForms no sondea ni rearma (su `FileSystemWatcher` puede quedar sin eventos si la
  raíz desaparece). El arranque síncrono del vigilante puede retrasar la apertura si una raíz
  de red tarda en responder al sondeo inicial.
- **Pruebas**: 6 unitarias de `watcher` (huella con altas/modificaciones/carpetas, UNC,
  ciclo de sondeo con raíz ausente/aparición/altas/bajas/reaparición sin avisos espurios,
  línea base estable, ciclo nativo con aparición/desaparición/reaparición y rearme, parada
  rápida); 2 de integración HTTP (carpeta ausente que aparece tras arrancar el servidor y
  archivo posterior; raíz borrada que se retira y se readmite al volver); 1 de la app
  (`should_wait_for_folders`). El E2E de la app y las regresiones están en §8.

Decisiones y divergencias conocidas respecto a WinForms:

- **IDs heredados**: se replica el comportamiento real — la clave numérica es el índice de la
  raíz en la lista actual (sin detectar reordenaciones); solo se acepta la forma numérica
  dentro de `R:`, `D:` o `F:`. El `0|ruta` suelto que menciona el contrato no existe como tal
  en el código WinForms y no se acepta.
- **Orden de hijos**: WinForms ordena con la colación cultural de .NET; Rust usa minúsculas
  Unicode con desempate por el nombre original. Es estable, pero puede diferir en nombres con
  acentos, mayúsculas o números; hay que fijar política y vectores antes de cerrar la fase 2.
- **Directorios reparse**: WinForms los lista en Browse y los cuenta en `childCount`; Rust los
  omite (igual que el escáner) para no exponer uniones que puedan salir de la raíz o crear
  bucles. Los **archivos** con atributo reparse (OneDrive) sí se cuentan.
- **Errores de Browse**: se conserva el comportamiento WinForms (500 + 501), no el 701/702
  estándar. `ObjectID` vacío o `-1` es inválido; solo ausente cae a `"0"`.
- **Miniaturas**: fieles a WinForms en tamaño (320×180), recorte centrado 16:9, calidad 86,
  hash del contenido, dedupe por checksum, índice por ruta con longitud + mtime .NET,
  validación de fuente (sin rehash en Browse), warmup a 2 hilos, JPG temporal + rename y
  anuncio solo con índice vigente + JPG. Divergencias conscientes: caché propia
  (`VibeDLNA-rs`, no compartida con WinForms), el índice replica el esquema de WinForms
  (`Path`, `Length`, `LastWriteUtcTicks`, `Checksum`, `DurationTicks`, `Technical`); un
  índice anterior sin los dos últimos campos se completa al calentar. `GetOrCreate` mide
  duración y técnicos en la misma pasada que la miniatura, antes de generar el JPG. El
  proveedor descarta el alfa del HBITMAP (JPEG opaco; evita miniaturas en blanco con PARGB) y
  el calentamiento se cancela y **espera** a la pasada anterior antes de reiniciar (WinForms
  deja solaparse brevemente la generación cancelada). Un rescan invalida el índice y relanza
  el warmup; los JPG ya listos se conservan.
- **Metadatos técnicos**: se replican las reglas de `MediaDescription.cs`: duración en ticks
  de 100 ns → `H:MM:SS.mmm` (truncando a ms), `resolution` solo con ancho y alto >0,
  `bitrate` = bits/8 en bytes/s (se omite si queda 0), `nrAudioChannels` entero positivo y
  `dc:description` con los códecs reconocidos y el layout de canales `1.0/2.0/5.1/7.1`. Las
  tablas de códecs (HEVC, H.264, VP9, AV1, MPEG-2; AAC, AC3, E-AC3, DTS, TrueHD, FLAC, Opus,
  MP3), los subtipos WAVE/KS y FourCC se portaron con sus vectores. El proveedor abre **un**
  property store por archivo y lee duración + 8 propiedades (WinForms usaba dos proveedores y
  dos aperturas); no hay coerción de tipos y cualquier fallo queda como «medido,
  desconocido». Las imágenes no llaman al proveedor (duración 0 y `Technical` vacío). Solo se
  lee `System.Video.TotalBitrate`, no `System.Audio.Bitrate`, igual que WinForms: un PCM WAV
  emite duración y canales pero no `dc:description` porque su formato no tiene nombre de
  códec. El resultado técnico se comparte por checksum entre rutas con igual contenido; la
  duración se mide por ruta. Browse y HTTP nunca miden ni abren el medio.
- **SSDP**: `SERVER` usa `Windows/10.0 UPnP/1.0 VibeDLNA/1.0`; el HTTP usa
  `Windows UPnP/1.0 VibeDLNA/1.0`. La IPv4 local se elige por la ruta por defecto (UDP connect
  sin envío) y, si no hay, `127.0.0.1`; no se enumeran todas las interfaces como
  `NetworkHelper` ni se reacciona a cambios de red.
- **Auto-rescan**: los filtros nativos son los del `FileSystemWatcher` de WinForms (nombre de
  archivo/carpeta, última escritura y tamaño, recursivo). Una ráfaga se asienta 150 ms antes
  de avisar (un archivo nuevo da `UpdateID` 1→2 y un solo aviso) y, si el aviso cae en el
  throttle de 500 ms, se reintenta hasta 1 s. Frente a WinForms, Rust añade supervisor de
  raíces ausentes, rearme nativo, sondeo de red y reserva; el detalle y los límites están en
  la sección «Auto-rescan robusto y espera de carpetas (ronda 6)». Las diferencias de
  temporización conocidas: la espera de 150 ms retrasa el primer rescan y los avisos en
  copias continuas; en red el aviso puede tardar hasta 10 s; WinForms no reintenta y no
  sondea ni rearma.

Integración en la app nativa (hecha en esta pasada):

- **Arranque**: si `autoStartServer` está activo y alguna carpeta configurada existe
  (`folders_can_start`), `main.rs` crea `DlnaServer` antes de mostrar la ventana con la UUID,
  puerto, nombre, carpetas y opciones de `AppSettings`. Un fallo al iniciar no impide abrir la
  app: se muestra en la nota de datos. Si hay carpetas configuradas pero ninguna existe
  todavía, no se inicia el servidor: un temporizador de Slint comprueba cada segundo y lo
  arranca en cuanto aparece alguna (ver la sección de la ronda 6); `start_server_with_ui`
  concentra el inicio desde el botón y desde ese temporizador.
- **Estado**: `ServerInfo { active, address, can_start }` se comparte entre el hilo de
  escaneo y la UI; `server_slot` conserva el `DlnaServer` vivo. El chip de cabecera muestra
  `SERVIDOR EN LÍNEA` (punto verde), `SERVIDOR DETENIDO` (con carpetas) o `SIN SERVIDOR`
  (sin carpetas). Bajo los botones se ve la dirección real `http://<ip>:<puerto>` o el aviso
  `PULSA INICIAR PARA COMPARTIR` / `AÑADE CARPETAS PRIMERO`.
- **Controles**: el botón principal alterna **INICIAR SERVIDOR** / **DETENER SERVIDOR**;
  **REESCANEAR** es ahora el botón secundario. Iniciar crea el servidor y relanza el escaneo
  de la UI; detener llama a `stop()` (byebye SSDP), libera el puerto y actualiza estado y
  textos; el botón está habilitado si el servidor está activo o hay alguna carpeta disponible,
  y deshabilitado si no hay carpetas y el servidor no está activo. `on_rescan` llama a `DlnaServer::rescan()` si
  está activo, además de relanzar el escaneo de la UI. Al salir de `ui.run()` se llama a
  `stop()` de forma ordenada, también si el bucle devuelve error.
- **Textos**: `apply_server_feedback` superpone el estado real al resumen del escaneo:
  activo → «BIBLIOTECA AL AIRE», detalle con «Servidor DLNA/UPnP activo en {dirección}.» y
  bahía «Servidor DLNA activo; esperando reproductor.»; detenido con carpetas → detalle con
  «El servidor DLNA está detenido.» y bahía «Servidor DLNA detenido; puedes iniciarlo cuando
  quieras.»; sin carpetas → bahía «Sin carpetas disponibles; no hay nada que emitir.».
  `apply_server_chrome` actualiza chip, botón y pista; las pruebas de `view_model` cubren los
  tres estados.
- **UI**: `AppData` expone `server-active`, `server-can-start`, `server-label`,
  `action-hint` y el callback `toggle-server`. `ActionButton` admite `signal-ghost` para el
  botón secundario sobre naranja. La ventana se titula «VibeDLNA — Fase 2», la cabecera
  muestra el chip dinámico y el panel de marcha marca el paso 3 como «EN CURSO».
- **Miniaturas y caché**: `main.rs` calcula la carpeta de caché con
  `resolve_thumbnail_cache_dir`: `VIBEDLNA_RS_CACHE_DIR` si está definida;
  `<data-dir>\ThumbnailCache` con `--data-dir` o `VIBEDLNA_RS_DATA_DIR`; si no,
  `%LOCALAPPDATA%\VibeDLNA-rs\ThumbnailCache` (o `VibeDLNA-rs-dev` con `VIBEDLNA_RS_DEV=1`).
  `start_server_instance` la pasa a `DlnaConfig::thumbnail_cache_dir`; el proveedor por
  defecto es el Shell de Windows y, si `DlnaConfig::media_probe` es `None`, se usa
  `WindowsMediaProbe` para los metadatos. El servidor crea la caché, arranca el warmup y lo
  reinicia tras cada rescan aceptado. Un fallo al crear la caché se registra y el servidor
  sigue sin miniaturas. La UI todavía no muestra el recuento de miniaturas ni los metadatos
  (llegarán con la fase 3).
- **Metadatos**: no requieren configuración adicional en la app: el warmup mide con
  `WindowsMediaProbe` por defecto y el DIDL los publica. Para pruebas se inyecta un
  `MediaProbe` falso en `DlnaConfig::media_probe`; con `DlnaConfig::for_test` no hay caché ni
  probe salvo que se configuren. La UI no muestra aún duración/resolución/códecs.
- **Auto-rescan y refresco de la UI**: `start_server_instance` fija
  `auto_rescan = settings.auto_scan` (por defecto `true`, importado de
  `AutoRescanLibrary`) y `on_library_changed` con un callback que, desde el hilo del watcher,
  pide un escaneo silencioso de la UI vía `slint::invoke_from_event_loop`. `RefreshState`
  guarda un `pending` si la UI ya estaba escaneando y lanza un único refresco al terminar,
  de modo que un cambio durante el escaneo inicial no se pierde. Los refrescos automáticos no
  cambian el titular ni la bahía; solo los escaneos manuales muestran «LEYENDO CARPETAS…».
  En la ronda 6 aún no había interruptor de `autoScan` en la UI; se añadió en Carpetas en la
  ronda 8.
- **Registro y QA**: los mensajes del servidor (`on_message`) pasan por `ActivitySink` y se
  ven en la pantalla de Actividad (sesión de 500 entradas) y en `VibeDLNA.log` desde la
  ronda 7. `VIBEDLNA_RS_QA_NO_SSDP=1`
  desactiva SSDP para QA y capturas; `VIBEDLNA_RS_CACHE_DIR` desvía la caché de miniaturas;
  el HTTP real sigue activo. `qa-capture.ps1` fija ambos para no tocar la red ni
  `%LOCALAPPDATA%` real. Las pruebas automáticas del núcleo usan `DlnaConfig::for_test`
  (SSDP fuera, `127.0.0.1`, sin miniaturas ni watchers) salvo las pruebas opt-in; las de
  miniaturas inyectan una carpeta temporal y un proveedor falso.

Pruebas y evidencia (acumuladas; las rondas 5–7 añaden lo indicado):

- `vibedlna-core` (**104 unitarias**): las 99 de las rondas 2–6 más 4 de `app_log` (formato
  `yyyy-MM-dd HH:mm:ss  mensaje`, creación de carpeta, rotación a los 40 bytes de prueba con
  sustitución del anterior, fallo de disco sin pánico y formato de la hora local) y 1 de
  `viewing` (`load_saved_snapshot` lee sin modificar los JSON ni crear temporales, y devuelve
  vacío si no existe la carpeta). `activity_log` añade aserciones directas de
  `matches_filter`. Las 99 anteriores: las 93 de las rondas 2–5 más 6 de `watcher` (huella con
  altas, modificaciones, carpeta nueva y vuelta a la línea base; UNC frente a ruta local;
  sondeo con raíz ausente que aparece, altas/bajas y reaparición sin avisos espurios; línea
  base estable sin cambios; vigilancia nativa con raíz ausente que aparece, cambios, borrado y
  reaparición con rearme; parada rápida). Las 93 anteriores: 74 de las rondas 2–4, 5 de
  `client_identity`
  (Player con id en minúsculas, Player sin modelo, VLC/Kodi, cliente desconocido por IP y
  rechazo de un formato de id/cierre incorrecto), 4 de `activity_log` (clasificación igual
  que WinForms, etiquetas, filtros por tipo/texto y registro de 500 con lo más reciente
  primero) y 10 de `viewing` (medición con redondeo y truncado, poda de «seguir viendo» con
  7 días/95 %/50, poda de reproductores con 30 días, carpetas/416/reproductores, VLC y
  desconocidos fuera de «seguir viendo», ventanas de 15/60 s con reloj falso, frases exactas,
  persistencia y recarga, archivos corruptos y `flush`). Las 74 anteriores incluyen
  `media_description` (6), metadatos en caché (4), `windows_media` (2), miniaturas y warmup.
- `tests/dlna_server_http.rs` (**21 de integración HTTP real sobre 127.0.0.1**): las 19
  anteriores más las 2 de raíces de la ronda 6:
  - `auto_rescan_arranca_cuando_aparece_una_carpeta_ausente`: el servidor arranca con una
    carpeta configurada que aún no existe (raíz DLNA vacía); al crearla con un archivo, la
    biblioteca la incorpora con su contenido, avisa a la UI y sigue detectando un archivo
    posterior.
  - `auto_rescan_retira_y_readmite_una_raiz_borrada`: con la carpeta presente, borrarla la
    retira de la biblioteca; recrearla con otro archivo la readmite con el contenido nuevo y
    sin el antiguo.
  - Las 4 de actividad de la ronda 5:
  - `actividad_browse_registra_carpeta_y_reproductor`: `Browse` de una carpeta con UA de
    Player emite «… abrió … (N de M)» una sola vez (página 0); metadata, raíz, página 1,
    `GetSystemUpdateID`, ConnectionManager y XML inválido no registran; VLC queda como
    reproductor visto sin entrar en «seguir viendo».
  - `actividad_video_viendo_seguir_viendo_416_y_persistencia`: GET de vídeo actualiza
    «viendo» y «seguir viendo»; al 96 % sale de «seguir viendo»; 416 emite su frase sin tocar
    «viendo»; HEAD/audio/imagen solo anotan; VLC y anónimo no entran en «seguir viendo»; los
    JSON se escriben con claves PascalCase y `LastSeen` UTC; tras parar y reiniciar se
    conservan.
  - `actividad_persiste_seguir_viendo_entre_arranques`.
  - `actividad_usa_duracion_y_calidad_de_la_cache_sin_medir_en_la_peticion`: con probe fijo
    HEVC (37 234 500 000 ticks), un GET de vídeo usa la caché y no vuelve a medir ni a generar
    miniatura (probe y provider = 1 llamada), con posición/duración en ms y «(1080p HEVC)».
  - Las 15 anteriores (rondas 2–4) siguen en verde y cubren:
    - auto-rescan real al crear un archivo; reintento cuando el aviso cae en el throttle;
      `auto_rescan=false` no relanza nada; aviso `on_library_changed` una sola vez por cambio
      (con debounce de 150 ms);
    - miniatura real por HTTP: JPG en caché, `albumArtURI` absoluto y exacto, `Cache-Control`
      inmutable, `Content-Disposition`, `Last-Modified`, `HEAD` sin cuerpo, `Range` ignorado
      (200 completo), mayúsculas/`.JPG`/query aceptados, 404 con `text/plain` para checksum o
      ruta inválidos, y proveedor no invocado por Browse ni por `/thumbnail`;
    - Browse sin `albumArtURI` ni JPG servido mientras el proveedor está bloqueado; tras
      soltarlo aparece el artwork y servir el JPG no vuelve a llamar al proveedor;
    - rescan con archivo nuevo: se calienta solo lo nuevo, se conserva el JPG anterior y el
      DIDL anuncia ambos;
    - DIDL con metadatos técnicos: con un probe fijo HEVC/E-AC3, el ítem de vídeo lleva
      `duration="1:02:03.450"`, `resolution="1920x1080"`, `bitrate="1000000"`,
      `nrAudioChannels="6"` y `dc:description` «HEVC · E-AC3 5.1»; la imagen no lleva atributos
      técnicos; Browse no vuelve a llamar al probe. El caso con proveedor bloqueado comprueba
      que los técnicos están en el DIDL antes de que exista el JPG (el artwork sigue ausente).
- `tests/ssdp_runtime.rs`: **prueba de humo real ignorada por defecto**; ejecutada a mano con
  `--ignored` sobre la red local, abrió UDP 1900, respondió cinco veces a un M-SEARCH
  multicast con las cabeceras esperadas y dejó de responder tras `stop()`. No se ejecuta en
  `cargo test` normal para no abrir el puerto SSDP ni anunciar en la LAN en cada pasada.
- `tests/shell_thumbnail.rs`: **prueba real de Windows Shell ignorada por defecto**. Genera un
  BMP de 80×60 con cuatro cuadrantes, obtiene la miniatura real por el proveedor y comprueba
  que es un JPEG 320×180 con los colores y la orientación correctos (recorte 4:3→16:9);
  también comprueba que un archivo inexistente o una escritura imposible devuelven `false`
  sin dejar JPG. Salida de esta pasada: JPG de 4012 bytes, 320×180, rojo/verde arriba,
  azul/amarillo abajo; 1 superada con `'--' --ignored --nocapture`.
- `tests/shell_metadata.rs`: **dos pruebas reales ignoradas por defecto**. La primera genera
  un WAV PCM estéreo de 0,45 s y comprueba que el Shell devuelve 4 500 000 ticks
  (0,45 s) y 2 canales; un archivo inexistente devuelve el resultado vacío. La segunda hace
  lo mismo con el archivo indicado en `VIBEDLNA_TEST_MEDIA` si está definida. Ejecutadas con
  el MP4 de QA (`clip-real.mp4`, 1 s): 2 superadas; el MP4 devolvió 10 000 000 ticks,
  640×360, 205 056 bps, 30 000 mili-fps, FourCC `H264`, subtipo WAVE AAC y 1 canal (el
  archivo es realmente mono).
- `vibedlna-app`: **36 pruebas** (19 previas + 5 de la ronda 4 + 1 de la ronda 6 + 11 de la
  ronda 7):
  - 5 de `activity`: sesión con más reciente primero, tope 500 y filtros; mapeo de las cinco
    píldoras; `record` escribe en `VibeDLNA.log`, añade a la sesión, avisa y clasifica; el
    callback de mensajes del servidor usa el mismo registro; la sesión nueva no carga el
    historial del archivo.
  - 5 de `view_model`: reloj/porcentaje/progreso; `Ago` con todos los tramos; id abreviado y
    `PlayerMeta`; filas de reproductores y «seguir viendo» (en vivo y con servidor detenido);
    filas y contador de Actividad.
  - 1 de `main`: `activity_log_display` (ruta real con `--data-dir`, simbólica con `%APPDATA%`
    normal o `-dev`).
  - Las 25 anteriores cubren `should_wait_for_folders`, etiquetas y pista del servidor,
    `folders_can_start`, feedback de servidor activo/detenido/sin carpetas, escaneo e
    importación. `start_server_instance`/`start_server_with_ui` reciben ahora un
    `MessageCallback`/`ActivitySink`; el inicio desde el botón y desde el temporizador
    comparte `start_server_with_ui`.
- Comando ejecutado: `.\scripts\cargo.ps1 test --workspace` → **161 superadas, 0 fallidas, 4
  ignoradas (SSDP real, miniatura Shell real y dos de metadatos Shell)**. Las cuatro se
  ejecutaron aparte con `'--' --ignored --nocapture` en rondas anteriores y pasaron; no se
  repitieron en las rondas 6–7. Log de la pasada final:
  `%TEMP%\vibedlna-r7-tests.log`.
- Se corrigió el wrapper `scripts/cargo.ps1`: antes perdía argumentos con guion (`-p` se lo
  comía PowerShell) y ahora pasa `$args` íntegro; el separador `--` debe escribirse `'--'`
  para que PowerShell no lo consuma.
- **Miniaturas reales de extremo a extremo** (build debug, ventana fuera de pantalla, SSDP
  desactivado, `--data-dir` aislado): con un JPEG 640×360, un PNG 400×400 y un MP4 H.264/AAC
  de 1 s generados para QA, el warmup real creó las tres miniaturas en
  `<data-dir>\ThumbnailCache` (7343, 6366 y 11443 bytes) y `index.json`; los tres JPG
  descargados por HTTP eran JPEG 320×180 válidos (verificado con Pillow; el de vídeo muestra
  el patrón de barras). `Content-Type: image/jpeg`, `Cache-Control: public, max-age=31536000,
  immutable`, `Content-Disposition: inline; filename="thumbnail.jpg"`, `HEAD` sin cuerpo,
  `Range: bytes=0-1` devolvió 200 con el JPG completo (7343 bytes), checksum inexistente
  404. `Browse` de `R:0` anunció los dos `albumArtURI` absolutos de las fotos; el cierre con
  `WM_CLOSE` fue limpio y liberó el puerto. La caché y el índice quedaron en el `--data-dir`,
  no en `%LOCALAPPDATA%` real.
- **Auto-rescan de extremo a extremo** (build debug, ventana fuera de pantalla): con
  `autoScan: true` y una carpeta con `uno.mp4`, el Browse de `R:0` devolvió `uno` y
  `UpdateID=1`; al crear `dos.mp4` sin pulsar nada pasó a `dos | uno` con `UpdateID=2`, y
  tras 900 ms seguía estable en `UpdateID=2` (un solo rescan gracias al debounce). Cierre
  limpio y puerto liberado.
- **Espera de carpetas y raíces dinámicas de extremo a extremo** (ronda 6; build debug y
  release final, ventana fuera de pantalla, `--data-dir` aislado, SSDP desactivado, puerto
  18216; `%TEMP%\vibedlna-rust-qa\app_r6_folders.ps1`): con `autoStartServer: true` y una
  única carpeta configurada aún inexistente, `description.xml` no respondía (el servidor no
  arrancó); al crear la carpeta con `clip-real.mp4`, `description.xml` pasó a 200,
  `Browse("0")` devolvió `USB` y su contenido `aparece`. Al retirar la carpeta, `Browse("0")`
  quedó vacío; al recrearla con `vuelve.mp4`, volvió `USB` con `vuelve`. Cierre limpio con
  `WM_CLOSE` y puerto libre. Evidencia: `%TEMP%\vibedlna-r6-folders-e2e.log` y
  `%TEMP%\vibedlna-r6-release-folders-e2e.log`.
- **Regresiones de la ronda 6** (build debug, fuera de pantalla): botones iniciar/detener
  (`app_r2_toggle.ps1`), actividad (`app_r5_activity.ps1`, 49,7 % y dos JSON), auto-rescan por
  archivo nuevo (`app_r3_rescan.ps1`, `UpdateID` 1→2 estable) y metadatos reales
  (`app_r4_metadata.ps1`) superadas; el E2E de actividad también se repitió sobre el release
  final. Logs en `%TEMP%\vibedlna-r6-reg-*.log` y `%TEMP%\vibedlna-r6-release-activity-e2e.log`.
- **Metadatos reales de extremo a extremo** (build debug, ventana fuera de pantalla,
  `--data-dir` aislado, SSDP desactivado): con el MP4 H.264/AAC de QA, el índice quedó con
  `DurationTicks=10000000` (1 s) y `Technical` = 640×360, 205 056 bps, 30 000 mili-fps,
  FourCC `H264`, subtipo WAVE AAC y 1 canal; el `Browse` de `R:1` devolvió
  `duration="0:00:01.000"`, `resolution="640x360"`, `bitrate="25632"` (205 056/8),
  `nrAudioChannels="1"`, `dc:description` «H.264 · AAC 1.0» y `albumArtURI`. Las dos fotos
  de `R:0` no llevaban `duration` ni `dc:description` y sí sus dos `albumArtURI`. Cierre
  limpio y puerto liberado.
- **Actividad de extremo a extremo** (ronda 5; build debug y release final, ventana fuera de
  pantalla, `--data-dir` aislado, SSDP desactivado): con UA de Player, `Browse` de `R:0` y
  `GET` con `Range: bytes=14000-28142` de `clip-real.mp4` (28 143 B) → 206 con 14 143 bytes y
  cierre limpio (`WM_CLOSE`, puerto libre). En `<data-dir>` quedaron `seguir-viendo.json` con
  `PlayerId=4f1ca92e`, `Percent=49.7`, `PositionMs=497`, `DurationMs=1000` y `UpdatedAt` UTC,
  y `reproductores.json` con `Key=player|4f1ca92e`, `Kind=VibeDlnaPlayer`,
  `Name=VibeDLNA Player · Hisense 65A6` e `Ip=127.0.0.1`; los archivos usan UTF-8 y claves
  PascalCase. El mismo resultado se repitió con el ejecutable final de
  `artifacts\rust-fase2\vibedlna.exe`. Detalle en §8.
- **Servidor desde la ventana** (release actual):
  con `autoStartServer:false`, un clic real en **INICIAR SERVIDOR** levantó HTTP (descripción
  200, `Browse` 200 con las tres carpetas), **DETENER SERVIDOR** cerró el puerto y
  `WM_CLOSE` terminó limpio. El autoarranque se probó en debug (descripción 200, `Browse`
  200, puerto liberado). Detalle en §8.
- **Release**: `target\release\vibedlna.exe` reconstruido con las pantallas de
  Actividad/Reproductores, el registro persistente y la navegación: **15.400.960 bytes**
  (ronda 7); `--version` → 0.1.0; `objdump -p` sin DLLs de MinGW; arrancó sin WinLibs en el
  PATH. La ronda 7 repitió sobre el release final: E2E de registro con rotación (previo de
  1 584 000 bytes → `VibeDLNA.previous.log`; log nuevo de 8 líneas, formato y frases
  correctos; cierre limpio), regresiones de botones (coordenada nueva), actividad, espera de
  carpetas y metadatos. Las pantallas nuevas se verificaron en la QA build con capturas del
  framebuffer y clic real de filtro; la ronda 6 había probado autoarranque y raíces
  dinámicas. Capturas definitivas en `rust/screenshots/`: `fase-2-biblioteca-oscuro.png`,
  `fase-2-biblioteca-claro.png` y `fase-2-sin-carpetas.png` **regeneradas en la ronda 7**
  con la barra de navegación (misma biblioteca, servidor activo, paso 3 en dos líneas), y
  **cuatro nuevas** `fase-3-actividad-oscuro/claro.png` y
  `fase-3-reproductores-oscuro/claro.png` con datos reales; `fase-2-ventana-titulo.png`
  sigue vigente.

### Ronda 8: Carpetas, Opciones y ajustes persistentes (2026-12-31)

**Qué se añadió**

- `vibedlna-app/src/folder_picker.rs`: selector nativo de carpeta con `IFileOpenDialog` y
  `FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST`, título propio, `Show` modal y
  `SIGDN_FILESYSPATH`; inicializa COM en apartamento STA y libera la ruta con
  `CoTaskMemFree`. Devuelve `None` al cancelar o si falla; fuera de Windows devuelve `None`.
  Añade la dependencia `windows 0.62` (COM, Shell y Shell Common) solo para Windows.
- `view_model.rs`: `AddFolderOutcome` (`Added`/`Duplicate`/`Empty`), `add_media_folder`,
  `remove_media_folder` (comparación sin distinguir mayúsculas), `ShareKind`,
  `share_enabled`, `set_share_enabled` (rechaza apagar el último tipo activo),
  `FolderPageRowData` y `folders_view` (nombre, ruta con conteos/tamaño del último escaneo,
  chip y tono `LISTA/PARCIAL/SIN ESCANEAR/SIN ACCESO/NO DISPONIBLE`), `DeviceNameChange` y
  `normalize_device_name` (recorta espacios, rechaza vacío y detecta «sin cambios»).
- `main.rs`: `folder_rows_model`, `refresh_folders_ui` y `refresh_options_ui`; el estado de
  refresco guarda el último `LibraryScan` para las filas; el temporizador de 2 s refresca
  Carpetas mientras está visible. `apply_server_chrome` publica la dirección en Opciones
  (real, «Se muestra al iniciar el servidor» o «—»). `data_dir_display` muestra la carpeta
  real con `--data-dir`/`VIBEDLNA_RS_DATA_DIR` y `%APPDATA%\VibeDLNA-rs[-dev]` en uso normal.
  Callbacks nuevos: añadir/quitar carpeta, tipos compartidos, auto-rescan, autoarranque y
  nombre.
- **Efectos de cada cambio**: `SaveOnly` (autoarranque); `RestartIfRunning` (auto-rescan y
  nombre); `RestartAndScanIfStopped` (añadir/quitar carpeta y tipos compartidos). Con el
  servidor activo se guarda, se detiene («Servidor detenido.»), se recrea el servidor con la
  configuración nueva (o, si no queda ninguna carpeta válida, se pasa a `SIN SERVIDOR` con
  «Agrega una carpeta para compartir por DLNA.» y escaneo silencioso) y se registra el
  arranque. Con el servidor parado se actualizan `can_start` y la cabecera y, para
  `RestartAndScanIfStopped`, se escanea con las opciones nuevas. Si `store.save` falla, se
  registra el error, se restaura la configuración anterior en memoria y la UI refresca desde
  ella: ni el disco ni la interfaz quedan desincronizados.
- `app.slint`: `ToggleSwitch`/`ToggleRow` accesibles (Espacio/Intro, foco visible),
  `CarpetasPage` (cabecera, AÑADIR CARPETA, panel COMPARTIDAS con filas de 64 px, LED, chip,
  QUITAR con variante `danger`, panel QUÉ SE COMPARTE con cuatro interruptores y nota al pie)
  y `OpcionesPage` (panel SERVIDOR con nombre + APLICAR, dirección y autoarranque; panel
  ACERCA DE con aplicación, versión, datos y aviso de las tareas pendientes). La barra de
  navegación pasa a cinco pestañas en orden Inicio, Carpetas, Reproductores, Actividad y
  Opciones. El panel de marcha de Inicio pasa a «Fase 3 · interfaz nativa en curso», con
  «Servidor DLNA/UPnP» e «Interfaz nativa» en curso; los textos de estado vacío mencionan ya
  la pestaña Carpetas.

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **165 superadas, 0
  fallidas, 4 ignoradas** (104 de `vibedlna-core`, 21 de integración HTTP y 40 de la app; 4
  opt-in de SSDP/Shell no repetidas en esta ronda). Las 4 pruebas nuevas de la app cubren
  alta/baja sin duplicados, el rechazo de apagar el último tipo, las filas de carpetas con y
  sin escaneo y `normalize_device_name`. Sin avisos de compilación.
- E2E de ajustes en QA build y release (detalle y evidencia en §8): cambios de tipos, quitar
  carpeta, último tipo protegido, auto-rescan apagado/encendido con `UpdateID` y log,
  autoarranque sin reinicio, `APLICAR` con el mismo nombre y recuperación tras un guardado
  fallido con `settings.json` bloqueado. Cierre limpio y puerto liberado.
- Como en WinForms, con `autoScan` apagado un archivo nuevo se ve al navegar (el catálogo
  enumera las carpetas en vivo); lo que el interruptor controla es el reescaneo: `UpdateID`,
  conteo de videos, log «Biblioteca DLNA actualizada.» y recalentamiento. Verificado en E2E:
  apagado, `UpdateID` 1→1 y 0 reescaneos; encendido, `UpdateID` 1→2 y 1 reescaneo tras
  copiar `tarde.mp4`.
- Capturas finales (QA build, framebuffer real, ventana fuera de pantalla): 12 imágenes en
  `rust/screenshots/`; nuevas `fase-3-carpetas-{oscuro,claro}.png` y
  `fase-3-opciones-{oscuro,claro}.png`; regeneradas Inicio (3), Actividad (2) y
  Reproductores (2) con la navegación de cinco pestañas. Revisadas ambas temáticas.
- Release final: **15.854.080 bytes** (31-12-2026 00:23:03), `--version` → 0.1.0, 29 DLLs solo
  del sistema, hash idéntico en `artifacts/rust-fase2/vibedlna.exe`. Regresiones de release
  superadas: log/rotación, botones, actividad, espera de carpetas, metadatos y el E2E nuevo
  de Carpetas/Opciones.

**Límites de la ronda**

- El diálogo nativo de Añadir carpeta **no se abrió** en QA (habría mostrado una ventana modal
  visible); compila y la lógica de alta está probada, pero falta probarlo a mano en escritorio,
  incluida la cancelación y rutas UNC.
- El cambio de nombre no se pudo teclear en la ventana por `WM_CHAR` (limitación ya vista en
  ronda 7); la validación está en pruebas unitarias y `APLICAR` se comprobó con el nombre sin
  cambios. Los interruptores nuevos no se probaron con teclado físico.
- No se añadieron tareas de Windows (inicio con Windows, bandeja, mantener despierto), ni
  edición de puerto (fijo 8210), ni paleta de comandos. `autoScan` apagado no oculta archivos
  nuevos al navegar (paridad con WinForms).
- SMB/UNC real y la prueba con VibeDLNA Player/TV siguen pendientes; no se probó un Windows 10
  limpio ni instalador. Sin commit, push, tag ni release publicada.

### Ronda 9: Paleta de comandos, navegación por teclado y pulido de Actividad (2026-12-31)

**Qué se añadió**

- `vibedlna-app/src/view_model.rs`: `CommandItem`, `command_catalog(server_active,
  dark_theme)` (9 comandos: cinco secciones, Iniciar/Detener servidor, Reescanear biblioteca,
  Añadir carpeta, Cambiar a tema claro/oscuro; con palabras clave de WinForms adaptadas),
  `normalize_command_query` (minúsculas, sin acentos latinos, ligaduras ni marcas
  combinables, espacios colapsados), `filter_commands` (puntuación 120/80/55/35/25/12/8 y
  empate por orden del catálogo), `palette_rows`, `palette_move_selection`,
  `palette_count_text` y `palette_empty_title`. 6 pruebas nuevas: catálogo dinámico, búsqueda
  sin acentos, prioridad de títulos, consulta vacía/sin resultados, normalización (incluida
  `Direccio\u{0301}n`) y selección/contadores/estado vacío. Total app: 46.
- `vibedlna-app/src/main.rs`: `PaletteState { query, selected }`, `palette_catalog`,
  `refresh_palette_ui` (filas, selección, contador, resumen accesible), `open_palette`,
  `close_palette` (cierra y devuelve el foco a la pestaña activa en el siguiente ciclo),
  `apply_palette_query` y `execute_palette_command` (invoca `select-section`,
  `toggle-server`, `rescan`, `add-folder` o `toggle-theme`). Callbacks `open-palette`,
  `close-palette`, `update-palette-query`, `move-palette` y `choose-palette`; un comando
  elegido cierra la paleta y se ejecuta en el siguiente ciclo del bucle de eventos (evita
  reentrancia y deja que la UI se repinte). `VIBEDLNA_RS_QA_PALETTE` y
  `VIBEDLNA_RS_QA_PALETTE_QUERY` abren/filtran la paleta al arrancar en la QA build.
- `vibedlna-app/ui/app.slint` y `assets/search.svg`: `CommandTrigger` en la barra de
  navegación (252×28 px, icono de lupa, «Buscar o ejecutar» y tecla `Ctrl K`), `PaletteRowView`
  (40 px, título, grupo en mono, selección con fondo y barra naranja, rol accesible de botón)
  y `CommandPaletteOverlay` (fondo opaco a pantalla completa, tarjeta de 640 px centrada a
  partir de 476 px de alto, buscador de 54 px con foco automático y subrayado naranja,
  estado vacío de 126 px, pie con atajos y contador, `TouchArea` de fondo que cierra). Un
  `FocusScope` raíz con `capture-key-pressed` intercepta Ctrl+K (alterna; ignora autorepetición)
  y Escape; la paleta atrapa flechas, PageUp/PageDown, Intro y Tab, y ejecuta la fila
  seleccionada o la pulsada. `NavTab`/`FilterChip` exponen `take-focus()`; la barra de
  navegación y la fila de filtros de Actividad envuelven sus controles en `FocusScope` con
  `capture-key-pressed` para Izquierda/Derecha/Inicio/Fin (el buscador de Actividad conserva
  sus flechas porque el capturador hace `reject` si tiene el foco). En Actividad el
  `VerticalLayout` de filas usa `alignment: start` y `vertical-stretch: 0` para que las filas
  no se estiren cuando hay pocas.
- Sin cambios de contrato DLNA. Sin dependencias nuevas (solo se añadió un SVG de 300 bytes al
  bundle de Slint).

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **171 superadas, 0
  fallidas, 4 ignoradas** (104 de `vibedlna-core`, 21 de integración HTTP y 46 de la app; las
  4 opt-in no se repitieron). Sin avisos. Log: `%TEMP%\vibedlna-r9-tests.log`.
- E2E de interacción (QA build y release final, ventana offscreen, consola oculta, clics
  Win32 y mensajes de teclado Win32): detalle en §8. Resumen: botón de paleta + clic en
  «Detener servidor»; Ctrl+K + PageDown + Intro → «Iniciar servidor»; paleta + flecha abajo +
  Intro → Carpetas y QUITAR Fotos; Escape + tres flechas derecha → Opciones con el
  interruptor de autoarranque; teclear «detener» + Intro → servidor detenido; clic fuera →
  paleta cerrada sin efecto. Todo con `WM_CLOSE` limpio y puerto liberado.
- Navegación de filtros: captura QA tras pulsar «Todo» y tres flechas derecha → píldora
  «Servidor» activa, 3 movimientos de servidor y filas compactas arriba (antes se estiraban
  a ~150 px con pocos resultados).
- Capturas definitivas (QA build, framebuffer real, ventana offscreen): **14**; nuevas
  `fase-3-paleta-oscuro.png` y `fase-3-paleta-claro.png`; regeneradas Inicio, Carpetas,
  Opciones, Actividad y Reproductores con el botón de paleta en la barra de navegación.
  Revisadas ambas temáticas, además de la paleta filtrada (`car`: 2 de 9, «Carpetas»
  seleccionada) y sin resultados (`zzz`: 0 de 9 y estado vacío).
- Release final: **16.057.344 bytes** (31-12-2026 01:12:40), `--version` → `vibedlna 0.1.0`,
  29 DLLs solo del sistema, hash idéntico en `artifacts/rust-fase2/vibedlna.exe`. Se
  repitieron sobre el release: E2E de la paleta/teclado, E2E de Carpetas/Opciones, log con
  rotación, botones, metadatos, actividad y espera de carpetas; todo superado.

**Límites de la ronda**

- El catálogo tiene 9 comandos y no incluye «Copiar dirección» (no hay portapapeles) ni
  «Buscar actualizaciones» (no hay actualizador); WinForms tiene 11. Al crecer el catálogo
  hará falta desplazamiento interno en la paleta (hoy caben 9 filas a 690 px de alto).
- El paso del puntero por una fila no mueve la selección (sí el clic); Tab/Mayús+Tab se
  aceptan sin efecto en la paleta, pero no se probó con teclado físico ni lector de pantalla.
  La normalización de búsqueda cubre acentos latinos y ligaduras habituales, no todo Unicode.
- Las pruebas de teclado se hicieron con `WM_KEYDOWN`/`WM_KEYUP` sobre la ventana real (no
  teclado físico); el tecleo real en el buscador de Actividad sigue sin automatizarse. La
  paleta no se cierra al perder el foco de la ventana (a diferencia del `Deactivate` de
  WinForms).
- Sin tareas de Windows, portapapeles, actualizador, SMB real ni TV. Sin commit, push, tag ni
  release publicada.

### Ronda 10: Tareas de Windows (2026-12-31)

**Qué se añadió**

- `vibedlna-app/Cargo.toml`: `slint` con la feature `system-tray` (añade `SystemTrayIcon`;
  arrastra `muda`, `softbuffer` y `arboard` en la compilación) y `windows-sys` con
  `Win32_Security`, `Win32_System_Power`, `Win32_System_Threading` y
  `Win32_UI_WindowsAndMessaging` además de los ya presentes.
- `src/platform.rs`: `startup_key_path()` (valor de entorno `VIBEDLNA_RS_STARTUP_KEY`, si no
  clave de QA `Software\VibeDLNA-QA\Run`, si no `Software\VibeDLNA-rs-dev\Run` en desarrollo,
  si no la clave Run real), `startup_command(exe, start_minimized)` (`"<exe>"` o
  `"<exe>" --minimized`), `startup_enabled_at`/`sync_startup_at` (leer, escribir, borrar;
  borrar valor o clave ausente es no-op), `startup_enabled`/`sync_startup` con el ejecutable
  actual, `acquire_single_instance(data_dir)` con mutex `Local\VibeDLNA-rs-<hash>` por carpeta
  de datos, `show_already_running_message()` (`MessageBoxW`) y `set_keep_awake(bool)`
  (`ES_CONTINUOUS|ES_SYSTEM_REQUIRED|ES_AWAYMODE_REQUIRED` o `ES_CONTINUOUS`). El valor de
  registro es **`VibeDLNA-rs`**, distinto del `VibeDLNA` de WinForms para no leerlo ni
  sobrescribirlo; no se toca el legado `FolderDlnaServer`.
- `src/main.rs`: `--minimized` en CLI/ayuda; candado de instancia única antes de cargar
  ajustes (segunda instancia sale con código 0; el aviso modal se omite en QA, desarrollo y
  con `--minimized`); al cargar, `start_with_windows` se sincroniza desde el registro y, si
  está activo, se refresca la ruta al arrancar; `refresh_keep_awake` calcula
  `keep_awake_wanted(ajuste, watching_now)` y solo llama a la API en transiciones, registrando
  «PC despierto mientras hay alguien viendo.» / «El PC vuelve a seguir el plan de energía.».
  Se crea la bandeja (`VibeTray`) con callbacks Mostrar (show + foco), Iniciar/Detener
  servidor (mismo `invoke_toggle_server`) y Salir (`quit_event_loop`), un temporizador de
  250 ms sincroniza `server-active`, y `on_close_requested` oculta la ventana si
  `minimizeToTray` y la bandeja existen (registrando el aviso) o llama a
  `quit_event_loop` para cerrar de verdad. Con `--minimized` y bandeja/ajustes activos se usa
  `run_event_loop()` sin mostrar la ventana; si no, `ui.run()`. Al salir se detiene el
  servidor, se libera la protección de energía y se suelta la bandeja.
  Callbacks nuevos de Opciones: `on_set_start_with_windows` (sincroniza registro y JSON con
  reversión de ambos si falla alguno), `on_set_minimize_to_tray` y `on_set_keep_awake`
  (`SaveOnly`; el último refresca la protección al momento). La bandeja solo se crea en uso
  normal o con `VIBEDLNA_RS_QA_TRAY=1`; `VIBEDLNA_RS_NO_TRAY=1` la desactiva. En QA/offscreen
  el registro se desvía a la clave de prueba.
- `ui/app.slint`: `export component VibeTray inherits SystemTrayIcon` con icono
  `app-icon.svg`, tooltip y título dinámicos, clic izquierdo y `Menu` con Mostrar,
  Iniciar/Detener servidor (título según `server-active`) y Salir; nueva tarjeta **WINDOWS**
  en la columna derecha de Opciones (alto 218 px, tres `ToggleRow` con sus notas) y nota de
  Acerca de actualizada; el paso 5 de Inicio pasa a «Quedan actualizador e instalador».
  `AppData` añade `start-with-windows`, `minimize-to-tray`, `keep-awake` y sus callbacks.
- `src/view_model.rs`: `keep_awake_wanted(keep_awake, watching_count)` y su prueba.
- Pruebas nuevas de la app: `startup_command` (comillas y `--minimized`), ida y vuelta real
  del registro en clave de prueba con limpieza, instancia única (segunda rechazada, mutex
  liberado al soltar), API de energía (activar/restaurar), política de energía y
  `--minimized` del CLI. Total app: **52**.

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **177 superadas, 0
  fallidas, 4 ignoradas** (104 de `vibedlna-core` + 21 HTTP + 52 de la app). Sin avisos. Log:
  `%TEMP%\vibedlna-r10-tests.log`.
- E2E detallado en §8, repetido en QA y **release final** (`app_r10_startup.ps1`,
  `app_r10_tray.ps1`, `app_r10_keepawake.ps1`): instancia única y liberación del mutex;
  interruptor «Abrir con Windows» y su relectura desde el registro con valor propio
  `VibeDLNA-rs`; cierre a bandeja con proceso y HTTP vivos; arranque `--minimized` sin ventana
  visible; cierre limpio con bandeja activa y `minimizeToTray=false`; protección de energía
  activada/liberada por la actividad real y por el interruptor. La clave Run real de Rust y
  el valor `VibeDLNA` de WinForms quedaron intactos.
- Regresiones sobre el release: paleta/teclado, Carpetas/Opciones E2E, log con rotación,
  botones, metadatos, actividad y espera de carpetas, todas superadas.
- Capturas definitivas: siguen siendo **14**; se regeneraron **Inicio** (oscuro, claro y
  vacío; paso 5 «Quedan actualizador e instalador») y **Opciones** en ambos temas con la
  tarjeta WINDOWS (los tres interruptores visibles: «Abrir con Windows» apagado, «Cerrar la
  ventana la deja en la bandeja» encendido, «Evitar que el PC se suspenda…» apagado). El
  resto de capturas de la ronda 9 sigue vigente.
- Release final: **16.151.552 bytes** (31-12-2026 01:53:16), `--version` → `vibedlna 0.1.0`,
  29 DLLs solo del sistema, hash idéntico en `artifacts/rust-fase2/vibedlna.exe`. Arrancó sin
  WinLibs en el PATH.

**Límites de la ronda**

- Las acciones del menú de bandeja y el clic izquierdo sobre el icono no se pulsaron en QA
  (el icono y su menú nativo no se automatizan); sí se comprobó que la bandeja se crea sin
  errores, que el cierre a bandeja mantiene proceso y HTTP, que `--minimized` no muestra
  ventana y que cerrar con `minimizeToTray=false` termina limpiamente.
- El `MessageBoxW` de instancia duplicada solo aparece fuera de QA/desarrollo y sin
  `--minimized`; no se mostró en las pruebas. En QA/desarrollo/`--minimized` la segunda
  instancia sale en silencio.
- El inicio con Windows se probó contra claves de prueba, no contra la clave Run real; no se
  probó un inicio de sesión real de Windows con la app arrancando minimizada. Se usa un valor
  propio `VibeDLNA-rs`; WinForms conserva `VibeDLNA`.
- La protección de energía se verificó por los mensajes de transición y la llamada a la API,
  sin medir la suspensión real del equipo; el temporizador de 2 s puede tardar hasta ~2 s en
  activarla o liberarla.
- Siguen pendientes: actualizador («Buscar actualizaciones»), «Copiar dirección» en la
  paleta, instalador/CI, teclado físico/Tab/lector, arrastre de la barra, tema del sistema en
  vivo, prueba manual del diálogo nativo y del nombre, SMB real y TV.


### Ronda 11: Actualizador de GitHub, portapapeles y paleta completa (2026-12-31)

**Qué se añadió**

- `vibedlna-app/Cargo.toml`: dependencias directas `serde_json`, `sha2`, `flate2` y
  `crc32fast` (ya estaban en el lockfile por `png`/núcleo; ahora también en la build normal) y
  features `Win32_Networking_WinHttp`, `Win32_System_DataExchange`, `Win32_System_Memory` y
  `Win32_System_Ole` de `windows-sys`. El release suma `winhttp.dll` del sistema.
- `src/updater.rs` (nuevo): `Version`/`parse_tag` (v opcional, sufijo tras `-`, 2–4
  componentes, réplica de `TryParseVersion`), modelos de release y resultado,
  `parse_release_json` (pura, con mensajes y estados equivalentes a WinForms), selección de
  asset nativo, allowlist de URLs (HTTPS de GitHub; loopback HTTP solo si la API está en
  loopback por QA), `check_for_update`, `download_and_start`, `prepare_and_start`,
  `sha256_file`, extracción ZIP propia (central directory, deflate/almacenado, CRC32, rechazo
  de cifrado/ZIP64/rutas absolutas o `..`/entradas duplicadas, límites de tamaño),
  `find_vibedlna_exe`, comprobación de escritura, script `apply-update.ps1` (espera 90 s,
  30 reintentos de copia, relanza y limpia) y lanzamiento oculto de PowerShell.
  WinHTTP: `WinHttpOpen` con proxy automático, `WinHttpConnect`, `WinHttpOpenRequest` con
  `WINHTTP_FLAG_SECURE`, redirect policy `ALWAYS`, timeouts 10/15/30/30 s, lectura por trozos.
  El nombre del asset decide la instalación: ZIP o `.exe` portable se reemplazan con el
  script; `VibeDLNA-rs-Setup-*.exe` se lanza como instalador (sin probar).
- `src/platform.rs`: `copy_text_to_clipboard` con `OpenClipboard` (10 reintentos de 20 ms),
  `EmptyClipboard`, `GlobalAlloc(GMEM_MOVEABLE)`/`GlobalLock`, `SetClipboardData(CF_UNICODETEXT)`
  y `CloseClipboard`; si se define `VIBEDLNA_RS_QA_CLIPBOARD_FILE`, escribe el texto en ese
  archivo en su lugar (QA).
- `src/main.rs`: `UpdaterState` tras `Arc<Mutex<…>>`; `refresh_updater_ui`,
  `start_update_check` (hilo + `invoke_from_event_loop`: estado «Comprobando…» → «Revisado hoy a
  las HH:mm · …», log «Actualizaciones: …»), `start_update_install` (estado «Descargando vX…»,
  resultado, y `quit_event_loop` si el script arrancó). Primera entrada en Opciones: comprueba
  una vez salvo entorno QA; `VIBEDLNA_RS_QA_UPDATE_AUTOCHECK=1` fuerza la auto-comprobación en
  QA. Callbacks `on_copy_address` (URL de `description_url()` o la URL local con puerto 8210
  y `/description.xml`; log y, si Opciones está visible, su nota), `on_check_updates` y
  `on_update_action` (comprueba o instala según `update-available`). `execute_palette_command`
  añade `server.copy` y `app.updates` (navega a Opciones y comprueba).
- `src/view_model.rs`: catálogo con `server.copy` («Copiar dirección», grupo Servidor) y
  `app.updates` («Buscar actualizaciones», grupo Sistema) → **11 comandos**, paridad con
  WinForms; pruebas de búsqueda y contadores actualizadas.
- `ui/app.slint`: `AppData` gana `update-status`, `update-busy`, `update-available` y callbacks
  `copy-address`, `check-updates`, `update-action`; contador inicial «11 COMANDOS». Opciones
  añade la sección **ACTUALIZACIONES** bajo SERVIDOR (cabecera, versión, estado y `ActionButton`
  `Buscar ahora`/`Actualizar`, deshabilitado mientras trabaja; `primary` solo cuando hay
  actualización). Acerca de y el paso 5 de Inicio se actualizan («Quedan instalador y
  empaquetado»). La tarjeta de la paleta ya no usa un alto fijo: `y: (parent.height -
  self.height) / 2 - 16px`, con lo que 11 filas (556 px) caben y quedan centradas.
- Pruebas nuevas de la app (+11): versiones/tags, release WinForms no compatible, selección de
  ZIP/instalador/portable, allowlist y loopback, estados UpToDate/Error, parseo de URLs y
  `local_http_allowed_for`, extracción ZIP con deflate/almacenado y búsqueda de ejecutable,
  rechazo de rutas inseguras y CRC incorrecto, SHA-256/script/escritura, y estado/auto-
  comprobación de actualizaciones. Total app: **63**.

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **188 superadas, 0
  fallidas, 4 ignoradas** (104 de `vibedlna-core` + 21 HTTP + 63 de la app). Sin avisos. Log:
  `%TEMP%\vibedlna-r11-tests.log`.
- E2E detallado en §8, en QA y **release final** (`app_r11_updates.ps1`,
  `app_r11_release_updates.ps1`): `app.updates` por paleta, `server.copy` con archivo aislado,
  consulta real HTTPS a GitHub (`v1.1.1` sin asset nativo), 404 del mock, instalación completa
  con redirect 302, reemplazo, relanzamiento verificado por marca y limpieza; y en release la
  auto-comprobación al abrir Opciones. Logs:
  `%TEMP%\vibedlna-rust-qa\vibedlna-r11-qa-updates.log` y
  `...\vibedlna-r11-release-updates.log`.
- Regresiones sobre el release final: paleta actualizada (11 comandos), tareas de Windows
  (ronda 10), log/rotación, botones, metadatos, actividad, espera de carpetas y
  Carpetas/Opciones, todas superadas.
- Capturas definitivas: siguen siendo **14**; se regeneraron **Inicio** (3, paso 5 «Quedan
  instalador y empaquetado»), **Opciones** (2, sección ACTUALIZACIONES y nota de Acerca de) y
  **paleta** (2, 11 comandos y alto dinámico).
- Release final: **16.312.320 bytes** (31-12-2026 02:45:33), `--version` → `vibedlna 0.1.0`,
  30 DLLs solo del sistema (incluye `winhttp.dll`), hash idéntico en
  `artifacts/rust-fase2/vibedlna.exe`.

**Límites de la ronda**

- No existe una release nativa publicada: la actualización real desde GitHub no se ha probado.
  Sí la consulta real a la API, la descarga con redirect 302 desde un mock local, la
  verificación SHA-256/tamaño, la extracción ZIP, el reemplazo y el relanzamiento con un
  ejecutable GUI inocuo. El asset instalador (`VibeDLNA-rs-Setup-*.exe`) no existe aún y su
  ruta de lanzamiento no se ejecutó.
- El portapapeles real del usuario no se tocó en QA (la copia se desvió a archivo); la API
  Win32 está compilada y su camino se ejecutó a través del desvío, pero no se leyó el
  portapapeles del sistema. Queda prueba manual.
- La auto-comprobación se omitió en QA para capturas; se forzó con
  `VIBEDLNA_RS_QA_UPDATE_AUTOCHECK=1` y se probó en el release con el mock. En producción se
  activa al entrar por primera vez en Opciones.
- La copia de dirección no tiene toast global como WinForms; si Opciones está visible usa su
  nota y siempre registra el resultado.
- Siguen pendientes: instalador/CI, empaquetado y licencia, teclado físico/Tab/lector,
  arrastre de la barra, tema del sistema en vivo, prueba manual del diálogo nativo y del
  nombre, bandeja interactiva, SMB real y TV.


### Ronda 12: Empaquetado reproducible, instalador Inno Setup y CI de Rust (2026-12-31)

**Qué se añadió**

- `build.rs`: genera el recurso `.rc` en `OUT_DIR` desde `CARGO_PKG_VERSION` (FILEVERSION,
  PRODUCTVERSION, FileVersion, ProductVersion, FileDescription «VibeDLNA nativo (Rust +
  Slint)», icono `assets/app.ico`) y lo compila con `windres`; se elimina `assets/app.rc`.
  `--version` y `VersionInfo` se validan en el empaquetado.
- `rust/scripts/package-release.ps1`: `-Version` (opcional, debe coincidir con
  `[workspace.package].version`), `-SkipTests`, `-SkipBuild`, `-SkipInstaller`. Ejecuta
  `cargo fmt --all -- --check`, `cargo test --workspace` y `cargo build -p vibedlna-app
  --release`; valida `--version` y `VersionInfo`; prepara `LEEME.txt` (sustituye `@VERSION@`),
  `TERCEROS.txt`, `OFL-Chivo.txt` y `OFL-ChivoMono.txt`; crea el ZIP, compila el instalador con
  ISCC (falla si falta salvo `-SkipInstaller`) y escribe `.sha256` y `SHA256SUMS.txt` (ASCII,
  hashes en minúsculas).
- `rust/installer/VibeDLNA-rs.iss`: Inno Setup 6, `AppId={{C7E4B0F2-4D5A-4E8B-9A3C-1F6D2B7E9C44}`,
  AppName «VibeDLNA nativo», carpeta `{localappdata}\Programs\VibeDLNA-rs`, grupo «VibeDLNA
  nativo», `OutputBaseFilename=VibeDLNA-rs-Setup-{#MyAppVersion}`, español (`Spanish.isl`),
  `PrivilegesRequired=lowest`, `x64compatible`, icono Emisora, accesos directos (escritorio
  opcional), desinstalador y `CloseApplications=yes`. Incluye exe, `LEEME.txt`, `TERCEROS.txt` y
  ambos textos OFL.
- `rust/packaging/LEEME.txt` y `TERCEROS.txt`: guía de usuario e inventario de terceros
  (Slint 1.19.1, Chivo OFL 1.1, Rust/crates de `Cargo.lock`, marca Emisora), con la licencia
  del proyecto pendiente.
- `.github/workflows/rust-windows.yml`: `push` (main, tags v*), `pull_request` y
  `workflow_dispatch`; `contents: read`; instala Rust GNU con rustup, cachea y descarga WinLibs
  16.2.0 (ZIP y SHA-256 fijados), configura `VIBEDLNA_MINGW_BIN`, instala Inno Setup con
  Chocolatey, ejecuta `rust/scripts/package-release.ps1` y sube `artifacts/rust-release/*`
  como artefacto `VibeDLNA-rs-windows`. **No tiene job de release ni escribe en GitHub.**
- `ui/app.slint`: el paso 5 de Inicio pasa a «Quedan PC limpio, firma y publicación» y la nota
  de Acerca de a «Bandeja, inicio con Windows, mantener despierto, actualizador e instalador ya
  funcionan. Quedan PC limpio, firma y publicación; WinForms sigue operativa.».
- `scripts/qa-capture.ps1`, documentación y sidecar actualizados; no hay cambios de
  funcionalidad en el núcleo ni en la app salvo los textos y el recurso de versión generado.

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **188 superadas, 0
  fallidas, 4 ignoradas** (104 core + 21 HTTP + 63 app). Log:
  `%TEMP%\vibedlna-r12-package-final.log`.
- Paquete final en `artifacts/rust-release/`: `vibedlna.exe` 16.312.320 bytes (SHA-256
  `e69aff5f…221a80`), `VibeDLNA-rs-windows.zip` 8.181.287 bytes (SHA-256
  `8d1d4b9b…f70ba4`), `VibeDLNA-rs-Setup-0.1.0.exe` 7.857.050 bytes (SHA-256 `31350190…2d865`),
  `.sha256`, `SHA256SUMS.txt`, `LEEME.txt`, `TERCEROS.txt` y textos OFL; todos los hashes
  verificados. El intento con `-Version 9.9.9` se rechaza sin tocar artefactos.
- E2E (`app_r12_packaging.ps1`): ZIP extraído y ejecutado en offscreen (HTTP 200, cierre
  limpio); instalación silenciosa en `D:\VibeDLNA-QA\installed-app`, archivos y hash
  correctos, entrada `VibeDLNA nativo 0.1.0` en Desinstalar, accesos directos, ejecución
  instalada (HTTP 200), desinstalación silenciosa sin restos de archivos, accesos ni registro.
  WinForms instalado, su entrada de desinstalación y el Run `VibeDLNA` intactos.
- E2E (`app_r12_selfupdate.ps1`): release v0.2.0 simulada con el ZIP empaquetado real y
  redirect 302; el actualizador existente lo descargó, verificó SHA-256 y tamaño, lo extrajo,
  reemplazó una copia del release y relanzó el release real (PID 30292 → 15384) en offscreen
  (`left=-4000`), con HTTP activo, log de arranque/servidor duplicado, mtime nuevo, carpeta
  temporal limpia y cierre limpio.
- CI: YAML de los dos workflows válido con PyYAML; URL de WinLibs responde 200, tamaño
  423.745.549 bytes y su SHA-256 coincide con el `sha256` de la API de GitHub. No se ejecutó en
  Actions desde este equipo.
- Capturas: 14; regeneradas Inicio (3) y Opciones (2) con los textos nuevos. Paleta sin cambios
  (ronda 11).

**Límites de la ronda**

- Instalador no firmado y sin licencia de proyecto decidida; incluye avisos de terceros y OFL,
  pero no sustituyen a la licencia de distribución.
- No se probó la interfaz interactiva del instalador (sí `/VERYSILENT`), ni instalar con la app
  abierta, ni la actualización automática lanzando el instalador desde el actualizador. El
  instalador usa identidad y carpeta propias para convivir con WinForms; el corte a un único
  instalador queda para el cierre de la paridad.
- No se probó en un Windows 10/PC limpio (ni con Visual C++ redistribuible, que no hace falta).
- El workflow de Rust no se ejecutó en GitHub Actions (sin push): se validaron sintaxis, URL y
  SHA-256 de WinLibs. La descarga/extracción de WinLibs en el runner y la ejecución con
  Chocolatey quedan por comprobar en el primer push.
- Siguen pendientes: firma, licencia y publicación; prueba en Windows 10/PC limpio; TV/SMB
  reales; teclado físico/Tab/lector; arrastre de la barra; tema del sistema en vivo; pruebas
  manuales de bandeja/portapapeles/diálogo/nombre; lanzar el instalador desde el actualizador.


### Ronda 13: batería de fallos del actualizador y firma Authenticode opcional (2026-12-31)

**Qué se añadió**

- `rust/scripts/package-release.ps1`: parámetros `-SigningCertificateThumbprint` y
  `-AllowUntrustedSigningCertificate`. Busca el certificado con clave privada en
  `Cert:\CurrentUser\My` o `Cert:\LocalMachine\My`; firma el `vibedlna.exe` copiado a
  `artifacts/rust-release` (antes de crear el ZIP y el instalador) y el instalador Inno Setup
  (después de ISCC y antes de calcular su `.sha256`), con `Set-AuthenticodeSignature`,
  SHA-256 y sello `http://timestamp.digicert.com`. Si el estado no es `Valid`, falla salvo
  `-AllowUntrustedSigningCertificate` (solo pruebas). Sin el parámetro, todo queda sin firmar
  y se indica en la salida. Los hashes y `SHA256SUMS.txt` se calculan después de firmar.
- Pruebas E2E nuevas (no unitarias; la suite sigue en 188):
  - `app_r13_updater_failures.ps1`, `r13_make_fixtures.py` y `r13_mock_server.py`: servidor
    local dinámico con 8 escenarios y copia del release en `D:\VibeDLNA-QA\fails-app`.
  - Escenarios de comprobación: tag `nightly` (versión inválida), HTTP 500 de la API y JSON
    inválido. Escenarios de instalación: SHA-256 incorrecto con tamaño correcto, tamaño
    publicado incorrecto, ZIP válido sin `vibedlna.exe`, archivo que no es ZIP y HTTP 500 del
    asset.
- Sin cambios en la app, el núcleo, la UI ni las capturas (siguen 14).

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **188 superadas, 0
  fallidas, 4 ignoradas** (104 core + 21 HTTP + 63 app). Log:
  `%TEMP%\vibedlna-r13-tests.log`.
- **Fallos del actualizador**: los 8 escenarios pasaron. En los 3 de comprobación la app quedó
  viva, sirviendo HTTP y sin iniciar descarga. En los 5 de instalación se registró el mensaje
  esperado (SHA-256, tamaño, ZIP sin exe, preparación/descarga), la app siguió viva y sirviendo,
  no se relanzó, el ejecutable de prueba conservó hash y mtime, no hubo otro proceso y la
  carpeta `%TEMP%\VibeDLNA-rs-Update` quedó vacía. El ejecutable de prueba quedó intacto al
  terminar. Log: `%TEMP%\vibedlna-r13-updater-failures.log`.
- **Firma Authenticode**: con un certificado autofirmado temporal (`CN=VibeDLNA Build Self-Signed
  Test`, `CodeSigningCert` en `CurrentUser\My`), `package-release.ps1 -SigningCertificateThumbprint
  <huella> -AllowUntrustedSigningCertificate -SkipTests -SkipBuild` firmó el `.exe`
  (16.297.496 bytes), el instalador (7.842.936 bytes) y el `.exe` dentro del ZIP. Ambos
  mostraron `Status=UnknownError` (raíz autofirmada no confiable, esperado), con firmante y
  sello de DigiCert presentes. El certificado se eliminó y el paquete se reconstruyó sin firmar:
  los artefactos finales tienen `NotSigned` y los hashes de abajo. Log:
  `%TEMP%\vibedlna-r13-signing-test.log`; reconstrucción:
  `vibedlna-r13-package-final.log`.
- **Artefactos finales sin firmar**: `vibedlna.exe` 16.312.320 B
  (`e69aff5fb0d79043015490de7363c0653da465a60c7e323f5f6569c374221a80`),
  `VibeDLNA-rs-windows.zip` 8.181.287 B
  (`8d1d4b9b8bba9ddbd277e7fff45735debe225fa8c4ddda50d3296769c8f70ba4`),
  `VibeDLNA-rs-Setup-0.1.0.exe` 7.857.050 B
  (`31350190612cc88522a8ab10721cbc9a5bd3ac46d98173444d5b558d1282d865`); `SHA256SUMS.txt`
  recalculado y coherente.

**Límites de la ronda**

- No hay certificado de firma de confianza: la firma se probó con autofirmado (cadena no
  confiable) y el sello de tiempo funcionó; queda pendiente el certificado real y su gestión
  como secreto en CI. Los artefactos finales no están firmados.
- La batería de fallos usa mock local y una copia del release; no sustituye a una release real
  publicada ni a Windows 10/PC limpio. No se probó el fallo por carpeta de destino sin permiso
  de escritura (se cubre con `can_write_directory` en código y la comprobación de escritura).
- Sin cambios en la app: siguen pendientes Windows 10/PC limpio, Actions, licencia y
  publicación, TV/SMB reales, teclado físico/Tab, arrastre, tema en vivo y pruebas manuales de
  bandeja/portapapeles/diálogo/nombre/instalador interactivo.


### Ronda 14: barra de desplazamiento arrastrable y tema del sistema en vivo (2026-12-31)

**Qué se añadió**

- `ui/app.slint` (`ScrollThumb`): el componente pasa a ser una barra con área sensible de 12 px y
  pulgar visual de 3 px en la misma posición que antes; `content-y` es `in-out` y se enlaza con
  `<=>` al `Flickable` en Reproductores (Vistos en la red y Seguir viendo), Actividad y Carpetas.
  `TouchArea` con `pointer-event`/`moved` guarda el punto de agarre y escribe `content-y` con
  límites; la rueda sobre la barra también desplaza. El pulgar usa `Theme.ink` con hover o
  pulsado y `Theme.line-strong` en reposo.
- `platform.rs`: `system_prefers_dark()` pasa a pública y admite `VIBEDLNA_RS_QA_THEME_KEY` para
  leer `AppsUseLightTheme` de una subclave de prueba (QA); la clave real sigue siendo
  `Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`.
- `main.rs`: `refresh_system_theme(ui, settings_state, activity)` se llama desde el temporizador
  de 2 s; solo actúa si `settings.theme == System`, compara `Theme.dark` con el valor de Windows
  y, si cambia, actualiza `Theme.dark` y registra «Tema del sistema: claro.» u «oscuro.». El botón
  «Cambiar tema» sigue fijando un tema explícito y guardándolo, con lo que la sincronización se
  detiene. No se añadió selector `System` a la UI.
- Sin cambios en el núcleo, el actualizador, el empaquetado ni las pruebas unitarias (188).

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **188 superadas, 0 fallidas,
  4 ignoradas** (104 core + 21 HTTP + 63 app; log `%TEMP%\vibedlna-r14-tests.log`).
- **Arrastre de barras** (`app_r14_scroll.ps1`, `vibedlna-r14-scroll-e2e.log`): fixture con 15
  reproductores y 14 entradas de «Seguir viendo». Captura base y captura tras arrastrar los dos
  pulgares de Reproductores con el ratón: las listas pasaron de mostrar arriba «Sala 13» a
  «Sala 6» (izquierda) y de «Sala 13» a «Sala 6/7» (derecha), con los pulgares al final; el
  resto de la pantalla no cambió. Capturas de QA `r14-scroll-before.png` y
  `r14-scroll-after.png`.
- **Tema en vivo** (`app_r14_theme.ps1`, `vibedlna-r14-theme-e2e.log`): con `theme=system` y la
  clave de prueba `HKCU\Software\VibeDLNA-QA-ThemeTests`:
  - `AppsUseLightTheme` 0 (captura base oscura) → 1 durante la ejecución: el log registra «Tema
    del sistema: claro.» y la captura de QA sale en tema claro; la preferencia guardada sigue
    siendo `system`.
  - Otra ejecución: 1 → «claro.», 0 → «oscuro.»; al pulsar «Cambiar tema» se guarda `theme=light`
    y dos cambios posteriores de la clave de prueba ya no alteran el log (2 líneas antes y
    después) ni el tema guardado.
  - La preferencia real de Windows quedó con el mismo valor antes y después; la clave de prueba
    se borró. Capturas de QA `r14-theme-baseline-dark.png`, `r14-theme-after-light.png`.
- **Release y paquete**: `package-release.ps1` completo (formato, 188 pruebas, build, ZIP, hashes
  e instalador) con los cambios; `app_r12_packaging.ps1` (portable, instalación/desinstalación
  silenciosa, ejecución) y `app_r12_selfupdate.ps1` (ZIP empaquetado real como release v0.2.0,
  redirect 302, reemplazo y relanzamiento del release en offscreen) repetidos y superados.
  Artefactos finales sin firmar: `vibedlna.exe` 16.312.320 B
  (`e69aff5fb0d79043015490de7363c0653da465a60c7e323f5f6569c374221a80`), `VibeDLNA-rs-windows.zip`
  8.181.287 B (`8d1d4b9b8bba9ddbd277e7fff45735debe225fa8c4ddda50d3296769c8f70ba4`),
  `VibeDLNA-rs-Setup-0.1.0.exe` 7.857.050 B
  (`31350190612cc88522a8ab10721cbc9a5bd3ac46d98173444d5b558d1282d865`); `SHA256SUMS.txt`
  recalculado y coherente. Logs: `vibedlna-r14-package.log`,
  `vibedlna-r14-packaging-e2e.log`, `vibedlna-r14-selfupdate-e2e.log`.
- Capturas estáticas: siguen siendo **14** y no se regeneraron (el pulgar en reposo conserva
  tamaño, color y posición). Las capturas de arrastre y tema son evidencias de QA fuera del
  repositorio.

**Límites de la ronda**

- Arrastre: probado con ratón en los dos paneles de Reproductores; Actividad y Carpetas comparten
  el componente pero no se arrastraron en E2E. No se probó arrastre táctil ni clic en la pista
  para saltar. El área sensible de 12 px ocupa el borde derecho de cada lista.
- Tema: solo aplica si `settings.json` guarda `System`; no hay selector `System` en la UI (el
  botón fija explícito). Refresco cada 2 s; si falla la lectura del registro se usa oscuro. El
  E2E usó una clave redirigida, no la preferencia real de Windows.
- Sin cambios en el resto de pendientes: Windows 10/PC limpio, Actions, certificado real, licencia
  y publicación; TV/SMB reales; teclado físico/Tab/lector; pruebas manuales de bandeja,
  portapapeles, diálogo nativo, nombre e instalador interactivo.


### Ronda 15: navegación con Tab y Mayús+Tab (2026-12-31)

**Qué se verificó**

- Slint 1.19 ya implementa el recorrido de foco con Tab/Mayús+Tab a nivel de ventana; no hizo
  falta cambiar código. Se comprobó en la ventana real con `app_r15_keyboard.ps1`, ventana
  offscreen, teclas Win32 (`WM_KEYDOWN`/`WM_KEYUP`) y la clave de inicio redirigida a una
  subclave de prueba (`VIBEDLNA_RS_STARTUP_KEY`). La API de actualización se apuntó a un puerto
  local sin servidor para que el botón «Buscar ahora» fallara de red sin salir a GitHub.
- **Recorrido verificado** (cada paso con Espacio; la app arranca en Opciones):
  - Tab desde sin foco → «Cambiar tema»; Espacio → `theme=light`. Después Tab (siguiente
    control), Mayús+Tab (vuelve al botón de tema) y Espacio → `theme=dark`: el recorrido inverso
    es exacto.
  - Mayús+Tab desde sin foco envuelve al último control de la página:
    1. mantener despierto → `keepAwake=true`;
    2. cerrar a bandeja → `minimizeToTray=false`;
    3. abrir con Windows → `startWithWindows=true` y valor `"<exe>" --minimized` en la clave de
       prueba;
    4. «Buscar ahora» → log «Comprobando actualizaciones en GitHub…» y, con el puerto de prueba
       cerrado, «No se pudo consultar GitHub en este momento.»; la app siguió viva;
    5. «Compartir al abrir la app» → `autoStartServer=false`.
  - Tab ×11 + Espacio desde sin foco → «Compartir al abrir la app» → `autoStartServer=false`
    (alcance hacia delante de los controles de la página).
  - Tab dentro de la paleta sigue atrapado por diseño y las flechas siguen moviendo la selección.
- **Anillo de foco**: capturas de QA `r15-focus-theme.png` (borde crema en «CAMBIAR TEMA») y
  `r15-focus-toggle.png` (borde crema en el interruptor «Compartir al abrir la app»). Las 14
  capturas estáticas de `rust/screenshots/` no cambian.
- La clave de pruebas `HKCU\Software\VibeDLNA-QA-Tests\r15-keyboard-*` se eliminó y la clave
  Run real quedó intacta; `VIBEDLNA_RS_QA_TESTS` no se usó en producción.

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **188 superadas, 0 fallidas,
  4 ignoradas** (104 core + 21 HTTP + 63 app). Log: `%TEMP%\vibedlna-r14-tests.log` (sin cambios
  de código desde la ronda 14).
- E2E `app_r15_keyboard.ps1`: todos los pasos superados. Log:
  `%TEMP%\vibedlna-rust-qa\vibedlna-r15-keyboard-e2e.log`. Capturas QA:
  `r15-focus-theme.png`, `r15-focus-toggle.png`.
- Sin cambios en código, artefactos, hashes, instalador, CI ni capturas estáticas; el release
  de la ronda 14 sigue siendo el vigente (`vibedlna.exe` 16.312.320 B, SHA-256
  `e69aff5f…221a80`).

**Límites de la ronda**

- Se usaron mensajes Win32, no un teclado físico; el lector de pantalla sigue sin probarse.
- El orden de tabulación sigue el árbol de la interfaz: primero la cabecera (tema), luego la
  barra de navegación y la paleta, y después los controles de la página; el orden no es
  configurable y no se verificó en todas las secciones (sí en Opciones, que concentra
  interruptores, botón de tema, nombre y actualizaciones).
- Dentro de la paleta Tab/Mayús+Tab se consumen para mantenerla modal; el foco vuelve a la
  pestaña activa al cerrarla.
- Sin cambios en el resto de pendientes (Windows 10/PC limpio, Actions, certificado real,
  licencia y publicación, TV/SMB, pruebas manuales de bandeja/portapapeles/diálogo/nombre,
  selector `System`, arrastre táctil/clic en pista).

### Ronda 16: reinstalación silenciosa con la app en marcha y estado de cierre (2026-12-31)

**Qué se verificó**

- **Reinstalación silenciosa con la app instalada en marcha** (`app_r16_install_running.ps1`):
  - Instalación silenciosa inicial en `D:\VibeDLNA-QA\installed-running-app`; se arrancó el
    `vibedlna.exe` instalado en offscreen con datos QA aislados (`APPDATA` redirigido,
    `VIBEDLNA_RS_QA_OFFSCREEN=1`, `VIBEDLNA_RS_QA_NO_SSDP=1`, `VIBEDLNA_RS_CACHE_DIR`) y
    servidor HTTP activo (PID 5624; `description.xml` respondía 200).
  - Segunda ejecución del instalador con `/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR=...`:
    **código 0 en 2,6 s**, el proceso anterior ya no estaba, no quedó ningún proceso
    `vibedlna` ni relanzamiento, el hash del `vibedlna.exe` instalado coincidía con el del
    paquete y el HTTP quedó abajo. El instalador cierra la app y no la vuelve a abrir.
  - Desinstalación silenciosa posterior: directorio y archivos eliminados.
  - Log: `%TEMP%\vibedlna-rust-qa\vibedlna-r16-install-running.log`.
- **Pasada E2E final sobre los artefactos vigentes**: portable desde el ZIP (hash y SHA-256
  coincidentes, HTTP 200), instalación silenciosa (archivos, hash, alta de desinstalación,
  accesos directos, ejecución instalada y desinstalación sin restos) y autoactualización con el
  ZIP real como release v0.2.0 (reemplazo y relanzamiento del release en offscreen, PID nuevo,
  HTTP activo); tema del sistema en vivo (oscur→claro, ida y vuelta y parada al fijar tema
  explícito, con clave de prueba y preferencia real intacta) y teclado (Tab/Mayús+Tab, Espacio,
  interruptores, actualizaciones y anillo de foco). Logs:
  `vibedlna-r16-{install-running,packaging-e2e,selfupdate-e2e,theme-e2e,keyboard-e2e}.log`.
  El arrastre de la barra no se repitió porque su fixture de 15 reproductores era temporal;
  sigue la evidencia de la ronda 14 y no hubo cambios de código.
- **Cierre de ciclo**: sin cambios de código, dependencias, versión, artefactos ni capturas en
  la ronda. Se crea `ESTADO_MIGRACION_RUST.md` con estado, evidencia, pendientes externos y cómo
  continuar.

**Verificación**

- `cargo fmt --all -- --check` correcto; `cargo test --workspace` → **188 superadas, 0 fallidas,
  4 ignoradas** (104 core + 21 HTTP + 63 app). Log: `%TEMP%\vibedlna-r16-tests.log`.
- Artefactos sin cambios: `vibedlna.exe` 16.312.320 B
  (`e69aff5fb0d79043015490de7363c0653da465a60c7e323f5f6569c374221a80`),
  `VibeDLNA-rs-windows.zip` 8.181.287 B
  (`8d1d4b9b8bba9ddbd277e7fff45735debe225fa8c4ddda50d3296769c8f70ba4`),
  `VibeDLNA-rs-Setup-0.1.0.exe` 7.857.050 B
  (`31350190612cc88522a8ab10721cbc9a5bd3ac46d98173444d5b558d1282d865`); `SHA256SUMS.txt`
  recalculado y coherente.

**Límites de la ronda y estado del objetivo**

- La reinstalación se probó en silencio y con la app instalada en marcha; la interfaz
  interactiva del instalador y la ruta del actualizador que lanza el instalador siguen sin
  probarse.
- El arrastre de la barra, los 8 fallos del actualizador y la firma con autofirmado son
  evidencia de rondas anteriores sobre el mismo código (sin cambios desde la ronda 14).
- La migración **no se declara terminada**: faltan licencia, certificado y firma reales,
  publicación de una release nativa, ejecución del workflow en Actions, Windows 10/PC limpio,
  TV/SMB reales, teclado físico/lector y pruebas manuales de bandeja, portapapeles, diálogo
  nativo, nombre e instalador interactivo. El objetivo automático se deja activo (ronda 16 de
  16); la app WinForms sigue operativa y no se hizo commit, push, tag ni release.

### Publicación de VibeDLNA nativo v0.1.0 (2026-12-31)

**Qué se publicó**

- **Release normal v0.1.0** en GitHub:
  <https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.0>, con etiqueta `v0.1.0` sobre el
  commit de publicación. Es una **app aparte** que convive con WinForms 1.1.1; no sustituye su
  instalación, datos, valor Run ni su release v1.1.1.
- **Licencia GPL-3.0-only** para todo el proyecto: `LICENSE` en la raíz (GNU GPL v3), metadatos
  `license` en el workspace Cargo, `package.json` del prototipo y textos del paquete. El
  instalador muestra la licencia y tanto el ZIP como el instalador incluyen `LICENSE`.
- **Assets** (los archivos de `artifacts/rust-release`): instalador
  `VibeDLNA-rs-Setup-0.1.0.exe` (7.857.050 B; SHA-256
  `31350190612cc88522a8ab10721cbc9a5bd3ac46d98173444d5b558d1282d865`), ZIP
  `VibeDLNA-rs-windows.zip` (8.181.287 B; SHA-256
  `8d1d4b9b8bba9ddbd277e7fff45735debe225fa8c4ddda50d3296769c8f70ba4`), `vibedlna.exe`
  (16.312.320 B; SHA-256 `e69aff5fb0d79043015490de7363c0653da465a60c7e323f5f6569c374221a80`),
  `LICENSE` (35.149 B), `LEEME.txt`, `TERCEROS.txt`, textos OFL, `.sha256` y `SHA256SUMS.txt`
  (8 entradas). Sin firmar; no hay certificado Authenticode de confianza.
- **Cambios de la ronda 17**: `LICENSE`; `license.workspace = true` (`GPL-3.0-only`);
  `package-release.ps1` copia `LICENSE` al ZIP y al instalador; Inno Setup usa `LicenseFile` y
  copia `LICENSE`; textos `LEEME.txt`/`TERCEROS.txt`; `package.json` del prototipo; textos de
  Inicio y Opciones en `app.slint` («Fase 5 · release 0.1.0 publicada», «Quedan PC limpio y
  firma»); capturas regeneradas: Inicio (oscuro, claro y vacío) y Opciones (oscuro y claro),
  5 de las 14; `.gitignore` deja de ocultar `rust/vibedlna-app/src/bin/qa_render.rs`.
- **CI y tags**: `rust-windows.yml` solo se dispara con tags `v0.*`; `build-windows.yml` ignora
  `v0.*` para que un tag de la app nativa no cree una release de WinForms. WinForms pasó en
  `main` (run 53020690604); el nativo pasó en `main` (run 53020690636) y en el tag `v0.1.0`
  (run 53022552915), tras añadir `rustfmt` al runner (el primer intento falló porque el perfil
  `minimal` no lo incluía). El tag `v0.1.0` no disparó WinForms. La release se publica desde los
  artefactos locales verificados; el workflow de Rust sube sus propios artefactos y no crea la
  release.
- **Verificación**: `cargo fmt --all -- --check`; `cargo test --workspace` → 188 superadas + 4
  ignoradas; `dotnet test` → 118 superadas; `dotnet build -c Debug` correcto; `pnpm lint` y
  `pnpm build` correctos; empaquetado completo; E2E de portable, instalación/desinstalación
  silenciosa, autoactualización con el ZIP real, reinstalación con la app en marcha (2,5 s) y
  comprobación de `LICENSE` instalado y visible en el ZIP. Logs `vibedlna-r17-*`.
- **Publicación verificada**: release normal `v0.1.0` con `isLatest=true`; sus 11 assets se
  descargaron de GitHub con SHA-256 idéntico a los locales y a `SHA256SUMS.txt`; la app consultó
  la release real y registró «Actualizaciones: Revisado hoy a las 16:21 · estás al día»
- **Límites**: artefactos sin firma Authenticode; la actualización real desde una release
  posterior aún no se prueba; Windows 10/PC limpio, TV/SMB reales, teclado físico/lector,
  instalador interactivo y pruebas manuales de bandeja/portapapeles/diálogo/nombre siguen
  pendientes. WinForms 1.1.1 sigue siendo la app operativa.

### Ronda 18: barra de título integrada, renderer software y versión 0.1.1 (2026-12-31)

- **Petición**: tras publicar la 0.1.0, el usuario pidió quitar el rótulo `NORMAL` de la esquina
  superior derecha de la app publicada e integrar la barra superior en la app. Para la nueva
  versión se confirmó **0.1.1** (semver válido en Cargo; el tag es `v0.1.1`).
- **Ventana sin marco nativo**: `AppWindow` usa `title: "VibeDLNA"`, `no-frame: true` y
  `resize-border-width: root.maximized ? 0px : 6px`. La cabecera de 64 px es la barra de título:
  `WindowMoveArea` permite arrastrarla; a la derecha quedan `CAMBIAR TEMA`, un divisor y los
  botones minimizar / maximizar-restaurar / cerrar. El componente nuevo `WindowButton` (40×32)
  usa iconos propios (cuatro SVG nuevos: `win-minimize`, `win-maximize`, `win-restore` y
  `win-close`), foco visible, etiqueta accesible, hover y activación con ratón, Espacio o Intro.
  `main.rs` añade los callbacks `on_minimize_window`, `on_toggle_maximize` y
  `on_close_window`; cerrar respeta la bandeja y `minimizeToTray` igual que el cierre nativo. El
  doble clic en la cabecera **no** maximiza: se usa el botón. El borde de redimensionado es de
  6 px salvo maximizada.
- **Renderer software por defecto**: si `SLINT_BACKEND` no está definido,
  `select_software_renderer()` usa `slint::BackendSelector` con backend winit y renderer
  `software` antes de crear la ventana; `main.rs` registra «Interfaz: renderer software activo
  (sin OpenGL).». Evita el OSD `NORMAL` que el entorno pinta sobre las ventanas OpenGL de Slint.
  `SLINT_BACKEND` sigue permitiendo forzar otro backend en pruebas. `opengl32.dll` continúa como
  dependencia estática del backend winit, pero el renderer activo no dibuja con OpenGL.
- **Textos, versión y capturas**: `Cargo.toml`, `Cargo.lock` e instalador `VibeDLNA-rs.iss` pasan
  a 0.1.1; `build.rs` genera FileVersion/ProductVersion 0.1.1 y descripción «VibeDLNA nativo
  (Rust + Slint)». Inicio muestra «Fase 5 · release 0.1.1 publicada», Opciones la nota de 0.1.1
  publicada y Acerca de la versión 0.1.1. Se regeneraron las **14 capturas** (13 de la app a
  1180 × 690 y el recorte de la cabecera integrada a 1180 × 64), revisadas en tema oscuro y
  claro; usan el puerto QA 18210 para no chocar con la app instalada en 8210.
- **Empaquetado y verificación local**:
  - `package-release.ps1` completo: `cargo fmt --all -- --check`, **188 pruebas Rust superadas
    y 4 ignoradas**, build release, ZIP portable, hashes e instalador Inno Setup 6.7.3. Log:
    `%TEMP%\vibedlna-r18-package.log`.
  - Artefactos finales (sin firmar): `vibedlna.exe` 16 351 744 B (SHA-256 `4fb8615e…587ed`),
    `VibeDLNA-rs-windows.zip` 8 196 979 B (`f6972efe…1dd54`), `VibeDLNA-rs-Setup-0.1.1.exe`
    7 864 869 B (`cbcd2183…fa69e`); `SHA256SUMS.txt` con 8 entradas, todas verificadas.
  - `app_r18_window.ps1` (ventana offscreen, puerto QA 18210): clic de tema dentro de la barra
    integrada (`dark`→`light`), minimizar con el botón (`IsIconic=true`), restaurar y cerrar con
    el botón (salida limpia); el log muestra el renderer software. Log:
    `vibedlna-r18-window-e2e.log`.
  - `app_r18_release_smoke.ps1`: extrajo y arrancó el **ZIP release real** en aislado (hash y
    versión 0.1.1, 6 archivos + `LICENSE`, HTTP 200 en 18210, renderer software, título
    `VibeDLNA` y cierre con el botón integrado). Log: `vibedlna-r18-release-smoke.log`.
  - Límites de estas pruebas: la ventana fue offscreen, sin ratón físico; `GetPixelFormat`
    devolvió 0 en ambos modos y no sirve para distinguir renderers (la evidencia es el log y la
    ausencia de OpenGL como renderer activo); el instalador 0.1.1 **se compiló pero no se
    ejecutó** sobre la instalación real del usuario (mismo AppId) para no alterar accesos
    directos ni el registro de desinstalación; la lógica del instalador no cambió desde la
    0.1.0 ya probada.

### Publicación de la actualización v0.1.1 (2026-12-31)

- **Commit, CI y tag**: commit `f4ee2db` «Lanza VibeDLNA nativo 0.1.1: barra de titulo integrada
  y renderer software» (32 archivos, +481/−292) en `main`. CI de `main` en verde: Rust
  `53042522675` y WinForms `53042522667`. Tag anotado `v0.1.1` (objeto `9377d2e`, apunta a
  `f4ee2db`): solo se disparó el workflow nativo, run `53044185169` en verde; `build-windows.yml`
  ignoró el tag `v0.*`.
- **Release**: <https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.1>, publicada el
  2026-12-31T22:00:52Z (19:00:52 local), normal (`draft=false`, `prerelease=false`,
  `isLatest=true`), id `505875971`, título «VibeDLNA nativo v0.1.1 (Rust + Slint)». **11 assets**
  (todos los de `artifacts/rust-release`): `VibeDLNA-rs-Setup-0.1.1.exe` 7 864 869 B
  (`cbcd2183…fa69e`), `VibeDLNA-rs-windows.zip` 8 196 979 B (`f6972efe…1dd54`), `vibedlna.exe`
  16 351 744 B (`4fb8615e…587ed`), `LICENSE`, `LEEME.txt`, `TERCEROS.txt`, textos OFL, `.sha256`
  y `SHA256SUMS.txt` (8 entradas). Sin firmar. Las notas se editaron a las 22:01:49Z con la
  actualización real verificada. La release WinForms `v1.1.1` conserva sus 3 assets intactos.
- **Verificación post-publicación**:
  - `verify_release_r18.ps1` descargó los 11 assets de GitHub a
    `%TEMP%\vibedlna-release-v0.1.1`; todos los SHA-256 y tamaños coinciden con
    `artifacts/rust-release` y con `SHA256SUMS.txt` (`assets_bad=0`, `sums_bad=0`). Log:
    `%TEMP%\vibedlna-rust-qa\vibedlna-r18-release-verify.log`.
  - **Actualización real 0.1.0 → 0.1.1** (`app_r18_real_update.ps1`): descargó el ZIP de la
    release 0.1.0 de GitHub y lo ejecutó en `D:\VibeDLNA-QA\update-real` con datos aislados,
    puerto 18210 y sin `VIBEDLNA_RS_UPDATE_API_URL`. La 0.1.0 (PID 21988) registró
    «Comprobando actualizaciones en GitHub…» y «Actualizaciones: Revisado hoy a las 19:01 · hay
    v0.1.1 disponible»; al pulsar **Actualizar** salió, el ejecutable se reemplazó por el de
    0.1.1 (hash `4fb8615e…587ed`) y se relanzó (PID 19208), registrando a las 19:01:34
    «Interfaz: renderer software activo (sin OpenGL).». Cierre limpio posterior. Log:
    `%TEMP%\vibedlna-rust-qa\vibedlna-r18-real-update.log`.
- **Limpieza y estado final**: se eliminaron `D:\VibeDLNA-QA` (95 archivos, 191,1 MB),
  `%TEMP%\vibedlna-release-v0.1.1` (11 archivos), `%TEMP%\VibeDLNA-rs-Update`,
  `%TEMP%\vibedlna-qa` y la clave `HKCU\Software\VibeDLNA-QA-Tests`; sin procesos de prueba ni
  puertos de prueba ocupados. La app real del usuario sigue viva (PID 25472) y sigue siendo la
  0.1.0 (`e69aff5f…221a80`); no se tocó su instalación. Se conservaron sus datos reales
  (`%APPDATA%\VibeDLNA-rs`, `%LOCALAPPDATA%\VibeDLNA-rs`) y el legado `%APPDATA%\VibeDLNA`
  (LastWriteTime 11-12-2026 17:08:39). El valor Run `VibeDLNA` de WinForms y el tema
  `AppsUseLightTheme=0` quedaron intactos; 0 certificados `*VibeDLNA*`. Los scripts y logs de
  QA de esta ronda se conservan en `%TEMP%\vibedlna-rust-qa` como evidencia.
- **Límites**: artefactos sin firma Authenticode; el doble clic en la cabecera no maximiza y el
  arrastre/redimensionado no se midió con ratón físico (ventanas offscreen); el instalador
  0.1.1 no se ejecutó sobre la instalación real; siguen pendientes TV/VibeDLNA Player y SMB/UNC
  reales, Windows 10/PC limpio, teclado físico y lector, instalador interactivo, ruta del
  actualizador que lanza el instalador, pruebas manuales de bandeja/portapapeles/diálogo/nombre
  y una actualización desde una release posterior a la 0.1.1. WinForms 1.1.1 sigue siendo la
  app operativa.

Pendiente para cerrar la fase 2 y continuar las fases 3–5:

1. **Validación cruzada** con VibeDLNA Player en una TV física (descubrimiento, Browse
   paginado de >8 elementos, reproducción, seek, reinicio y reanudación, miniaturas,
   `UpdateID`, metadatos y actividad). Sin esa prueba no se puede declarar interoperabilidad
   real.
2. **Auto-rescan en red real**: probar el sondeo con un recurso SMB/UNC real, raíces reparse y
   copias grandes; medir el coste del sondeo y de la espera de carpetas en redes lentas.
3. **Cierre de interfaz y bandeja**: teclado físico y lector de pantalla (Tab/Mayús+Tab ya
   validados con mensajes Win32), prueba manual del diálogo de carpeta y del cambio de nombre, de
   las acciones del menú de bandeja (Mostrar,
   Iniciar/Detener, Salir), del clic en el icono, del aviso de instancia duplicada y de la
   copia real al portapapeles; arrastre táctil/clic en la pista de la barra y en el resto de
   listas; selector `System` de tema en la UI.
4. **Validación final y firma**: prueba en PC limpio y Windows 10, inicio de sesión real
   con `--minimized`, interfaz interactiva del instalador y ruta del actualizador que lanza el
   instalador, certificado de firma Authenticode real y su uso en CI, y una actualización real
   desde una release posterior a la 0.1.1 (la 0.1.0→0.1.1 ya se verificó en la ronda 18);
   doble clic para maximizar (no implementado) y arrastre/redimensionado de la barra con ratón
   físico. La release v0.1.1, bajo GPL-3.0-only y sin firmar, está publicada y verificada; el
   workflow de Rust pasó en Actions en `main` (run 53042522675) y en el tag `v0.1.1` (run
   53044185169), y WinForms en `main` (run 53042522667).
