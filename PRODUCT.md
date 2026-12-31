# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

The primary user is someone at home running VibeDLNA on a Windows PC, next to the screen or desk where they started it. They open it for short, practical sessions: turn the server on, confirm the TV can see the library, add or remove a folder, glance at what is playing, and check what happened. Desktop Windows is the confirmed primary setting; the prototype also adapts to a narrow viewport.

## Product Purpose

VibeDLNA makes the media folders on that PC visible to DLNA/UPnP players on the home network, without accounts or uploads. Success is a server that is clearly on, a library the TV can reach, and a short path to the handful of actions a person actually performs.

## Positioning

Your PC is the source and the TV is the destination. Files stay on the home network and the player reads the original; the job of the interface is to make that transfer of availability obvious and controllable.

## Operating Context

A home LAN with a Windows desktop, local and removable drives, and one or more televisions or players (the example library uses a Hisense 65A6 and Kodi in the living room). Sessions are brief and often repeated around watching something. The current desktop app is WinForms 1.1.1 with five sections; the web layer in `web-prototype/` is a separate prototype with in-memory example data and no backend connection yet.

## Capabilities and Constraints

- Five sections and their jobs are preserved: **Inicio** (server state, address, library totals, watching now, recent activity), **Carpetas** (shared folders, media types, add/remove with validation and undo), **Reproductores** (seen devices, resume list), **Actividad** (filterable session log), **Opciones** (device name, Windows and power preferences, update check, library credits).
- Keep **light and dark themes**, the **VibeDLNA name and existing logo**, and keyboard access: `Ctrl+K` command palette, `Esc`, visible focus and focus return, plus reduced-motion support.
- The prototype is a visual and interaction layer only: no real DLNA traffic, filesystem reads, backend or update service. Example data must stay recognizably example data.
- Existing technical base stays usable: React 19 + TypeScript + Vite 8 + Tailwind CSS 4, shadcn/ui over Radix, cmdk, Sonner, NumberFlow and Magic UI, but none of them dictates the visual world.
- Do not touch the WinForms executable or its build for this redesign.

## Brand Commitments

VibeDLNA, Spanish-language product voice and version 1.1.1 stay. The user explicitly asked for a redesign of our own that does not follow the current interface, the earlier mockup, or the video's prescribed look; both themes are part of the product, not a toggle added afterward. On 2026-12-30 the user rejected the old camera mark («el logo se va mal, diseñalo de 0») and a new identity called **«Emisora»** was created from scratch: a V drawn as a patch cable between two round terminals, with two broadcast arcs leaving the right terminal; the wordmark is «VibeDLNA» in Chivo ExtraBold, lowercase except the capital V and DLNA, and the app icon is the symbol in ink on signal orange. The new mark replaces the old camera logo in the web prototype and in the WinForms executable, installer, window/tray icons and title bar; it lives in `brand/`. The old mockup keeps the previous mark.

## Evidence on Hand

Real example data lives in `web-prototype/src/lib/dlna.ts`: two shared folders (`D:\Multimedia`, `D:\Series`), 5 videos / 2 songs / 3 images, players `Hisense 65A6` and `Kodi (Salón)`, `Dune: Parte dos` at 42 %, `Severance · T1E03` at 68 %, and a six-line session log. The new brand kit lives in `brand/` (`vibedlna-brand-sheet.png`, vector symbol and icon, ICO, transparent lockups, icon PNG sizes); its only type dependency is Chivo / Chivo Mono. The old camera mark remains only in the old mockup. There are no photographs of the physical setup, no real TV captures and no verified download or update endpoint; none may be invented as evidence.

## Product Principles

1. **The switch is the truth.** Whether the server is sharing is the first thing the screen answers, before any statistic.
2. **Show the handoff from PC to player.** Library, folders and devices should read as one local circuit, not as unrelated admin pages.
3. **Short sessions deserve direct controls.** Frequent actions are visible, reversible where it matters, and never buried in a settings maze.
4. **Household calm, not enterprise theater.** The tool is used in a home; data density is honest, jargon is explained in the product's own Spanish.
5. **Simulation is labeled as simulation.** Example counts, players and update results never masquerade as live backend data.

## Accessibility & Inclusion

Keyboard operation is a first-class path (command palette, tab order, focus return and focus traps in overlays). Controls keep semantic roles and names. Text and states must meet readable contrast in both themes. Motion communicates state only and respects `prefers-reduced-motion`.

## Rumbo nativo: Rust + Slint (fases 1–2, 2026-12-30)

La app operativa sigue siendo WinForms 1.1.1; además, el usuario decidió migrarla a una app
**nativa en Rust con Slint** (sin Tauri ni WebView2), con **reescritura limpia** de código y
datos propios, **sin MSVC** (toolchain GNU/WinLibs) y para **Windows 10/11 x64**. La frontera
DLNA/UPnP con VibeDLNA Player y el puerto 8210 se conservan; WinForms sigue disponible hasta la
paridad.

- **Fase 1 entregada:** núcleo Rust (`vibedlna-core`: ajustes, catálogo, escaneo real de
  biblioteca e IDs del contrato) y shell nativo Slint (`vibedlna-app`) con la identidad
  «Emisora» y la dirección «Bahía de señal» adaptada a ventana de escritorio, en ambos temas.
  El shell muestra lecturas y carpetas reales y permite reescanear.
- **Fase 2 en curso:** el servidor DLNA/UPnP está portado en `vibedlna-core` (HTTP, SSDP,
  ContentDirectory, ConnectionManager y medios con Range/HEAD/206/416) **y conectado a la
  ventana**: arranca con la app si hay carpetas, muestra chip y dirección reales, permite
  iniciar/detener/reescanear y se detiene ordenadamente al cerrar. Además, genera
  **miniaturas** JPEG 320×180 con Windows Shell, con caché por SHA-256 del contenido, anuncio
  `albumArtURI` y `/thumbnail/<hash>.jpg` inmutable, y aplica **auto-rescan robusto** por
  cambios en disco (notificación nativa con debounce 150 ms y sondeo cada 10 s para red;
  raíces que aparecen/desaparecen y se rearman; espera de carpetas configuradas al arrancar,
  con autoarranque del servidor en cuanto aparecen; refresco silencioso de la UI). Además mide y
  publica **metadatos técnicos** (duración, resolución, bitrate, canales y códecs en
  `res@…` y `dc:description`) con Windows Shell durante el calentamiento; Browse nunca mide.
  Además registra la **actividad de reproducción 1.1.0** (identidad por User-Agent/IP, «viendo
  ahora», «seguir viendo», reproductores vistos y frases del registro) y la persiste en
  `seguir-viendo.json` y `reproductores.json` dentro de la carpeta de datos nativa. Lo cubren **188 pruebas** más cuatro
  pruebas reales opt-in (SSDP, miniatura Shell y dos de metadatos Shell). El estado detallado
  está en `MIGRACION_RUST.md` §10.
- **Fase 3 en curso (cinco pantallas):** la ventana nativa no tiene marco nativo de Windows: la
  cabecera es la **barra de título integrada** (arrastre con `WindowMoveArea` y controles
  minimizar, maximizar/restaurar y cerrar). La app usa el **renderer software** de Slint por
  defecto, sin OpenGL ni el OSD «NORMAL» del entorno. Tiene barra de navegación con
  **Inicio**, **Carpetas**, **Reproductores**, **Actividad** y **Opciones**. Reproductores
  muestra «Vistos en la red» y «Seguir viendo» con datos reales (en vivo o guardados con el
  servidor detenido); Actividad muestra el registro de la sesión (500 líneas) con filtros por
  tipo y búsqueda; cada mensaje se escribe además en `VibeDLNA.log` con hora local y rotación
  a 1 MiB. **Carpetas** lista lo compartido con su estado del último escaneo, permite añadir
  con el diálogo nativo del Shell, quitar, activar o desactivar Video/Música/Imágenes y
  encender o apagar la detección de cambios. **Opciones** edita el nombre en la TV y el
  autoarranque, y muestra la dirección real y la carpeta de datos. Los ajustes se guardan en
  `settings.json`; los que el servidor lee al arrancar lo recrean si está activo y, si el
  guardado falla, se revierte el estado en memoria y se conserva el archivo anterior. La
  **paleta de comandos** (botón «Buscar o ejecutar · Ctrl K» y atajo Ctrl+K) busca secciones y
  acciones sin distinguir mayúsculas ni acentos, con flechas, PageUp/PageDown, Intro y Esc;
  devuelve el foco a la pestaña activa al cerrar y tiene los **11 comandos** de WinForms,
  incluidos «Copiar dirección» y «Buscar actualizaciones». Las pestañas y las píldoras de
  Actividad se recorren con flechas e Inicio/Fin, y las filas de Actividad no se estiran con
  pocos resultados. La barra de desplazamiento de las listas (Reproductores, Actividad y
  Carpetas) se arrastra con el ratón y acepta rueda; si el tema guardado es `System`, la app
  sigue el tema de Windows en vivo cada 2 s. Tab y Mayús+Tab recorren los controles con foco
  visible y Espacio/Intro los activan (validado con mensajes Win32 en Opciones). Las capturas de `rust/screenshots/` (14) incluyen la paleta con 11
  comandos, la tarjeta WINDOWS y la sección ACTUALIZACIONES en Opciones, y el panel de marcha
  actualizado («Fase 5 · release 0.1.1 publicada» y paso 5 «Quedan PC limpio y firma»).
- **Fase 4 casi cerrada (tareas de Windows y actualizador):** la app es de **instancia única**
  por carpeta de datos y muestra la ventana en la **bandeja del sistema** con menú Mostrar /
  Iniciar-Detener servidor / Salir. «Cerrar la ventana la deja en la bandeja» oculta la
  ventana sin detener el servidor; `--minimized` permite arrancar oculta. «Abrir con
  Windows» registra la app en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` con el
  valor propio `VibeDLNA-rs`, sin tocar el `VibeDLNA` de WinForms. «Evitar que el PC se
  suspenda mientras alguien ve algo» mantiene el equipo despierto solo mientras hay alguien
  en «Viendo ahora». Los tres interruptores viven en la tarjeta WINDOWS de Opciones. La
  sección **ACTUALIZACIONES** consulta `releases/latest` con WinHTTP nativo, muestra estado y
  «Buscar ahora»/«Actualizar», y solo acepta assets nativos (`VibeDLNA-rs-windows.zip`,
  `VibeDLNA-rs-Setup-*.exe` o `vibedlna.exe`). Al instalar verifica tamaño/SHA-256, extrae el
  ZIP de forma segura y lanza un PowerShell oculto que reemplaza y relanza el ejecutable.
  «Copiar dirección» está en la paleta. Las acciones del menú de bandeja, el aviso modal de
  instancia duplicada y la copia real al portapapeles no se probaron interactivamente en QA;
  el inicio con Windows se probó con una clave de registro redirigida. El actualizador se
  probó con la API real de GitHub (entonces v1.1.1 de WinForms, sin asset nativo), con un mock
  local con redirect, instalación, reemplazo y relanzamiento, contra la release nativa v0.1.0
  publicada (la app la reconoció como actual) y con la actualización real 0.1.0 → 0.1.1 desde
  GitHub en una copia aislada. Falta probar una actualización desde una release posterior a la
  0.1.1.
- **Fase 5 (release publicada):** `rust/scripts/package-release.ps1` valida la versión de
  Cargo, ejecuta formato/pruebas/build release y genera `VibeDLNA-rs-windows.zip` (con
  `vibedlna.exe`, `LICENSE`, `LEEME.txt`, `TERCEROS.txt` y textos OFL), su `.sha256`,
  `SHA256SUMS.txt`, el instalador `VibeDLNA-rs-Setup-0.1.1.exe` con Inno Setup (AppId y carpeta
  propios, español, página de licencia) y su hash. Se probaron en local la
  instalación/desinstalación silenciosa con accesos directos y ejecución, el ZIP portable, la
  autoactualización usando ese ZIP real como release simulada (reemplazo y relanzamiento del
  release en offscreen) y la reinstalación con la app en marcha. La **release v0.1.1 se publicó
  el 31-12-2026** como app aparte, bajo GPL-3.0-only y sin firmar; los tags `v0.*` disparan el
  workflow de Rust y los `v1.*` el de WinForms. Los workflows de Rust y WinForms pasaron en
  Actions y el nativo también en el tag `v0.1.1`. La ronda 18 integró la barra de título en la
  cabecera y pasó al renderer software por defecto. La ronda 13 añadió firma Authenticode opcional
  (probada con un certificado autofirmado temporal; los artefactos finales no están firmados) y
  una batería de 8 fallos del actualizador (SHA-256, tamaño, ZIP sin ejecutable, ZIP inválido,
  HTTP 500 de API/asset, tag y JSON inválidos) con mensajes correctos y ejecutable intacto.
  Faltan la prueba en Windows 10/PC limpio y un certificado de firma real.
- **Datos:** `%APPDATA%\VibeDLNA-rs` con importación única y de solo lectura de la
  configuración WinForms; el archivo antiguo no se modifica.
- **Todavía no existe:** edición de puerto (fijo 8210) ni un certificado de firma de código
  aplicado. La release nativa v0.1.1 ya está publicada (GPL-3.0-only, sin firmar) como app
  aparte; el instalador, ZIP, hashes, `LICENSE`, workflow de CI y firma Authenticode opcional
  existen y se probaron en local. El actualizador (incluidos 8 escenarios de fallo), «Copiar
  dirección» y «Buscar actualizaciones» están implementados y la paleta tiene los 11 comandos
  de WinForms. El servidor conectado, las miniaturas, los metadatos, la actividad y el
  auto-rescan (incluida la aparición, desaparición y vuelta de una carpeta) se probaron de
  extremo a extremo en local, pero no con el reproductor Android ni con una TV; el sondeo no se
  probó contra un SMB real; la UI aún no muestra el recuento de miniaturas ni los metadatos
  técnicos. El selector nativo de carpeta y el cambio de nombre no se automatizaron en QA.
  WinForms y la app nativa no deben usar el puerto 8210 a la vez.
- **Licencia:** VibeDLNA se distribuye bajo GPL-3.0-only (`LICENSE` en la raíz). Slint 1.19.1
  se usa en modalidad open source GPLv3 (existen alternativas royalty-free/comerciales de
  Slint); las fuentes Chivo están bajo SIL OFL 1.1. El instalador muestra la licencia y el ZIP y
  el instalador incluyen `LICENSE` y `TERCEROS.txt`. Plan, riesgos y criterios en
  `MIGRACION_RUST.md` y `rust/README.md`.
