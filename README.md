# VibeDLNA

App de Windows para compartir carpetas como servidor DLNA/UPnP en la red local.

> **Migración en curso (fases 2–5).** La app WinForms descrita aquí sigue siendo la operativa. En
> [`rust/`](rust/README.md) está la app nativa en Rust + Slint (shell visual y biblioteca) y su
> servidor DLNA/UPnP (HTTP, SSDP, ContentDirectory y medios con Range) ya conectado a la
> ventana: arranca con la app, muestra la dirección real, se puede iniciar, detener y
> reescanear, genera miniaturas con Windows Shell, espera carpetas que aparecen más tarde y
> detecta cambios en disco, también en raíces que aparecen/desaparecen (auto-rescan robusto).
> Publica también metadatos técnicos (duración, resolución, bitrate, canales y códecs) en el
> DIDL y registra la actividad de reproducción (viendo ahora, «seguir viendo», reproductores
> vistos), que ya se muestra en pantallas de Actividad y Reproductores y se guarda en
> `VibeDLNA.log`. La ventana ya tiene las cinco secciones, Carpetas y Opciones gestionan de
> verdad carpetas, tipos compartidos, auto-rescan, autoarranque y nombre, y la **paleta de
> comandos (Ctrl+K)** con los 11 comandos de WinForms y navegación por flechas cubre las
> acciones principales. La app nativa ya tiene instancia única, bandeja, cierre a bandeja,
> `--minimized`, inicio con Windows, mantener despierto, actualizador de GitHub y copia de la
> dirección. La **release nativa v0.1.1 ya está publicada** como app aparte que convive con
> WinForms 1.1.1, bajo **GPL-3.0-only** y **sin firmar**:
> [descargar release v0.1.1](https://github.com/SPxMM3R1/VibeDLNA/releases/tag/v0.1.1).
> El instalador y el ZIP se probaron en local, incluida la reinstalación silenciosa con la app en
> marcha. Faltan la validación con el reproductor Android/TV, la prueba de SMB real, la prueba en
> un PC limpio/Windows 10, la interfaz interactiva del instalador y la firma Authenticode. Estado,
> evidencia y pendientes en [`ESTADO_MIGRACION_RUST.md`](ESTADO_MIGRACION_RUST.md); decisiones,
> fases y contrato que se conserva en [`MIGRACION_RUST.md`](MIGRACION_RUST.md).

## Uso

1. Abre `VibeDLNA.exe`. La ventana tiene cinco secciones en el riel izquierdo:
   - **Inicio**: el botón de encendido comparte o detiene el servidor; la dirección para la TV se copia con **Copiar**; **Reescanear** vuelve a revisar las carpetas. Muestra cuántos videos, canciones e imágenes hay, cuántas miniaturas están listas, lo que se está viendo ahora y los últimos movimientos.
   - **Carpetas**: agrega o quita carpetas compartidas, con su estado (lista, escaneando o no disponible), y elige qué se comparte: video, música, imágenes y detección de cambios.
   - **Reproductores**: los equipos que pidieron algo al servidor y lo que cada uno dejó a medio ver.
   - **Actividad**: el registro de la sesión, con filtros por tipo (reproducción, navegación, servidor, errores) y búsqueda. El registro completo queda en `%APPDATA%\VibeDLNA\VibeDLNA.log`.
   - **Opciones**: nombre en la TV, dirección, compartir al abrir la app, inicio con Windows, cerrar a la bandeja, evitar que el PC se suspenda mientras alguien ve algo, y actualizaciones. Cada cambio se guarda al instante.
2. Pulsa **Ctrl+K** o **Buscar o ejecutar** en la barra superior para abrir el menú de comandos: filtra secciones y acciones por nombre (sin distinguir mayúsculas ni acentos) y se maneja con flechas, **Enter** y **Esc**.
3. Cambia entre modo claro y oscuro con el botón ☾ / ☀ de la barra de título.
4. Cerrar la ventana la deja en el área de notificación si la opción está activada. Desde la bandeja puedes mostrarla, iniciar o detener el servidor, o salir.

Los controles de la ventana se manejan con **Tab**, **Enter/Espacio** y, en el riel o en los filtros de Actividad, con las flechas. Los avisos breves se pausan mientras el puntero está encima y se descartan con un clic.

## App nativa en Rust (fases 1–5)

La siguiente generación de VibeDLNA se está escribiendo como app nativa en **Rust + Slint**,
sin WebView2 y sin MSVC. El primer corte ya funciona:

- **Núcleo** (`rust/vibedlna-core`): configuración propia, importación única de la configuración
  de WinForms (UUID, puerto 8210, carpetas y opciones), catálogo de medios, escaneo real de la
  biblioteca e IDs estables del contrato DLNA/UPnP. Incluye ya el **servidor DLNA/UPnP**:
  SSDP (alive/byebye/M-SEARCH), `description.xml`, SCPD, ContentDirectory (Browse y
  paginación), ConnectionManager, medios con `Range`/`HEAD`/206/416, landing page,
  **miniaturas con calentamiento Windows Shell**, **metadatos técnicos** (duración,
  resolución, bitrate, canales y códecs), **actividad de reproducción 1.1.0** (identidad de
  clientes, «viendo», «seguir viendo», reproductores vistos y frases del registro) y
  **auto-rescan robusto** (raíces dinámicas, sondeo de red y espera de carpetas), **registro
  `VibeDLNA.log`** con rotación, **navegación entre Inicio, Carpetas, Reproductores, Actividad
  y Opciones** y **paleta de comandos (Ctrl+K)** con búsqueda sin acentos y los 11 comandos
  de WinForms, con **188 pruebas** en verde y cuatro pruebas reales opt-in (SSDP,
  miniatura Shell y dos de metadatos Shell).
- **App nativa** (`rust/vibedlna-app`): ventana Slint con la marca **Emisora**, tipografías
  Chivo, dirección «Bahía de señal», tema claro/oscuro persistente, recuentos reales, lista de
  carpetas y **servidor conectado**: chip de estado real (`SERVIDOR EN LÍNEA` /
  `SERVIDOR DETENIDO` / `SIN SERVIDOR`), dirección `http://<ip>:<puerto>`, botones
  **Iniciar/Detener servidor** y **Reescanear**, autoarranque si `autoStartServer` está activo
  y parada ordenada (byebye SSDP) al cerrar. El icono «Emisora» está en el ejecutable y en la
  ventana. La **barra de título está integrada** en la cabecera (sin barra nativa de Windows):
  se arrastra desde la cabecera y lleva a la derecha los controles minimizar, maximizar/restaurar
  y cerrar. La app usa el **renderer software** de Slint por defecto, sin OpenGL ni el OSD
  «NORMAL» del entorno. Las miniaturas se generan por SHA-256 del contenido en
  `%LOCALAPPDATA%\VibeDLNA-rs\ThumbnailCache` (aislada con `--data-dir`) y el auto-rescan
  vigila las carpetas con notificación nativa de Windows (debounce 150 ms) o sondeo cada 10 s
  en red, y la app espera carpetas configuradas que aún no existen. Los metadatos se
  miden con Windows Shell durante el calentamiento y el DIDL publica `duration`, `resolution`,
  `bitrate`, `nrAudioChannels` y `dc:description` con los códecs; Browse nunca mide.
  La ventana incluye barra de navegación con **Inicio**, **Carpetas**, **Reproductores**
  («Vistos en la red» y «Seguir viendo», en vivo o con los datos guardados), **Actividad**
  (sesión de 500 líneas, filtros y búsqueda) y **Opciones** (nombre en la TV, dirección real,
  autoarranque y ruta de datos). **Carpetas** lista lo compartido con su estado del último
  escaneo, añade mediante el diálogo nativo del Shell, quita, elige tipos compartidos y
  activa o desactiva la detección de cambios; los ajustes se guardan en `settings.json` y
  recrean el servidor cuando hace falta. `VibeDLNA.log` guarda la sesión y rota a 1 MiB.
  La **paleta de comandos** (botón en la barra de navegación o Ctrl+K) busca secciones y
  acciones sin distinguir mayúsculas ni acentos y se maneja con flechas, PageUp/PageDown,
  Intro y Esc; al cerrarla, el foco vuelve a la pestaña activa. Las pestañas y las píldoras de
  Actividad también se recorren con flechas e Inicio/Fin. En Windows, la app es de instancia
  única por carpeta de datos, vive en la bandeja con menú (Mostrar, Iniciar/Detener, Salir),
  puede cerrarse a la bandeja, arrancar con `--minimized` y registrarse para abrirse con
  Windows (`HKCU\...\Run`, valor propio `VibeDLNA-rs`); el interruptor «Evitar que el PC se
  suspenda…» solo actúa mientras hay alguien viendo. Todo se ajusta en la tarjeta WINDOWS de
  Opciones. La sección **ACTUALIZACIONES** consulta GitHub (WinHTTP nativo), comprueba
  tamaño/SHA-256, extrae el ZIP y reemplaza el ejecutable mediante un PowerShell oculto;
  solo acepta assets nativos (`VibeDLNA-rs-*` o `vibedlna.exe`), así que las releases
  actuales de WinForms se muestran como no compatibles. La paleta incluye «Copiar
  dirección» y «Buscar actualizaciones». La barra de desplazamiento de las listas se
  arrastra con el ratón y acepta rueda; si el tema guardado es `System`, la app sigue el
  tema de Windows en vivo (el botón «Cambiar tema» fija un tema explícito). Tab y Mayús+Tab
  recorren los controles y Espacio/Intro los activan (validado con mensajes Win32).
- **Publicación y límites**: la release **v0.1.1** está publicada como app aparte, bajo
  GPL-3.0-only y sin firmar; el puerto sigue fijo en 8210. El instalador y el ZIP portable se
  generan con `rust/scripts/package-release.ps1` y se probaron en local, incluida la
  reinstalación con la app en marcha; no hay prueba en un PC limpio/Windows 10 ni firma
  Authenticode. La UI aún no muestra los metadatos ni el recuento de miniaturas, y el diálogo
  nativo de carpeta y el tecleo real del nombre no se automatizaron en QA. La prueba con
  VibeDLNA Player en una TV física sigue pendiente. La UI nativa y WinForms no deben usar el
  puerto 8210 a la vez.

Para probarla (Windows x64, con Rust GNU y WinLibs; ver [`rust/README.md`](rust/README.md)):

```powershell
cd rust
.\scripts\cargo.ps1 test --workspace
.\scripts\cargo.ps1 run -p vibedlna-app '--' --data-dir "$env:TEMP\vibedlna-demo" --media "D:\Peliculas"
```

Sin `--data-dir`/`--media` usa `%APPDATA%\VibeDLNA-rs` e importa la configuración de WinForms en
el primer arranque. Las capturas de esta fase están en [`rust/screenshots/`](rust/screenshots/).
El plan por fases, la arquitectura, el contrato que se conserva y las licencias están en
[`MIGRACION_RUST.md`](MIGRACION_RUST.md).

Empaquetado reproducible de la app nativa (formato, pruebas, release, ZIP, hashes e instalador
Inno Setup):

```powershell
cd rust
.\scripts\package-release.ps1
# Firma Authenticode opcional (certificado con clave privada en CurrentUser\My o LocalMachine\My)
.\scripts\package-release.ps1 -SigningCertificateThumbprint "HUELLA_DEL_CERTIFICADO"
```

Deja en `artifacts\rust-release\` el ejecutable, `LICENSE`, `LEEME.txt`, `TERCEROS.txt`, los
textos OFL, `VibeDLNA-rs-windows.zip` (+ `.sha256`), `VibeDLNA-rs-Setup-0.1.1.exe` (+ `.sha256`)
y `SHA256SUMS.txt`. Requiere Inno Setup 6 para el instalador (`-SkipInstaller` lo omite). El
workflow [`.github/workflows/rust-windows.yml`](.github/workflows/rust-windows.yml) instala Rust
GNU + WinLibs + rustfmt, ejecuta ese empaquetado y sube los artefactos; la release se publica
aparte. Los tags `v0.*` son de la app nativa y los `v1.*` de WinForms. Los workflows de Rust y
WinForms pasaron en Actions en `main`, y el nativo también en el tag `v0.1.1`. La release v0.1.1
está publicada sin certificado de firma aplicado, bajo GPL-3.0-only y con `LICENSE` dentro del
ZIP y del instalador.
La firma Authenticode opcional está implementada y probada con un certificado autofirmado
temporal; el actualizador tiene probados 8 escenarios de fallo sin modificar el ejecutable.

## Licencia

VibeDLNA se distribuye bajo la **GNU General Public License, versión 3** (`GPL-3.0-only`).
El texto completo está en [`LICENSE`](LICENSE) y el código fuente en este repositorio (etiqueta
de la release). La app nativa usa Slint 1.19.1 en su modalidad GPLv3; las fuentes Chivo y Chivo
Mono están bajo SIL Open Font License 1.1. El detalle de terceros está en
[`rust/packaging/TERCEROS.txt`](rust/packaging/TERCEROS.txt) y se incluye en el ZIP y en el
instalador.

## Compilacion

Cada cambio enviado a `main` se prueba y se compila automaticamente en GitHub Actions sobre Windows. El resultado queda disponible en la ejecucion del workflow como artefacto `VibeDLNA-windows`, con el ejecutable autocontenido y el instalador.

Para compilar manualmente en una maquina Windows con .NET 8 instalado:

Para crear una publicacion autocontenida de un solo archivo y ejecutar las pruebas:

```powershell
.\build-release.ps1
```

El ejecutable queda en `artifacts\publish\VibeDLNA.exe`. Si Inno Setup 6 esta instalado, el mismo comando genera `artifacts\installer\VibeDLNA-Setup-1.0.0.exe`.

Para preparar una release versionada, usa una etiqueta con formato `vMAJOR.MINOR.PATCH`:

```powershell
.\build-release.ps1 -Version "v1.0.1"
```

El comando tambien genera `artifacts\release\VibeDLNA-windows.zip` y su archivo `.sha256`. En GitHub, el workflow de WinForms publica esos paquetes automaticamente con etiquetas `v1.*` y superiores; los tags `v0.*` pertenecen a la app nativa.

La firma Authenticode es opcional y requiere un certificado instalado:

```powershell
.\build-release.ps1 -SigningCertificateThumbprint "HUELLA_DEL_CERTIFICADO"
```

### Modo de desarrollo (solo Debug)

En una compilación Debug, con la variable `VIBEDLNA_DEV=1`, la app usa otro mutex, la carpeta `%APPDATA%\VibeDLNA-dev`, la caché de miniaturas `%LOCALAPPDATA%\VibeDLNA-dev`, el puerto 8211 y el nombre «VibeDLNA DEV». No escribe el inicio con Windows. Así puede correr junto a una instalación real sin compartir su configuración. En Release no existe.

## Notas

- Si una carpeta compartida está en un disco que se monta tarde (USB o red), al abrir con Windows la app espera: revisa cada 5 s y comparte en cuanto aparece. Si solo faltaba una parte, comparte lo disponible y reinicia el servidor cuando llega lo demás. Detener el servidor a mano deja de esperar.
- Maximizada, la ventana ocupa el área de trabajo del monitor y no tapa la barra de tareas.
- La primera vez, Windows puede pedir permiso de firewall. Permite acceso en red privada para que la TV lo encuentre.
- La app anuncia el servidor por DLNA/UPnP y sirve video, musica e imagenes comunes.
- No convierte ni transcodifica archivos: el reproductor debe soportar el formato y codec del archivo original.
- Las miniaturas de los medios compatibles se construyen y conservan en `%LOCALAPPDATA%\VibeDLNA\ThumbnailCache`. El nombre del archivo usa el SHA-256 del contenido completo, por lo que un medio duplicado, renombrado o movido a otra carpeta reutiliza la misma miniatura. Windows las prepara en segundo plano, al iniciar y después de cada reescaneo, mediante su proveedor nativo de miniaturas. El servidor solo anuncia `albumArtURI` cuando el JPG ya está listo; si Windows no puede obtener una imagen, el contenido sigue navegable sin artwork. No existe una ruta HTTP de generación bajo demanda.
- En **Opciones > Actualizaciones**, la app consulta la ultima release publica de `SPxMM3R1/VibeDLNA`. Si encuentra una version superior, descarga el ZIP publicado, comprueba su tamano y SHA-256 cuando GitHub lo proporciona, reemplaza el ejecutable al cerrar y vuelve a abrir VibeDLNA. Si se distribuye una release sin ZIP, tambien puede iniciar el instalador `VibeDLNA-Setup-*.exe`.
- El registro de actividad persistente queda en `%APPDATA%\VibeDLNA\VibeDLNA.log`.
- El icono de la ventana, barra de tareas, bandeja, ejecutable e instalador de la app WinForms usa ya la marca nueva «Emisora»; la barra de título dibuja el símbolo sin caja junto a «VibeDLNA».
- En Windows 11 compatible, la ventana activa Mica automaticamente. En otras versiones usa el fondo propio de la app.
- Las tres familias de librerías de UI citadas en el video de referencia están resumidas en [librerias_ui_video.md](librerias_ui_video.md).
- El mockup interactivo de la integración de UI está en [mockups/ui-integracion/index.html](mockups/ui-integracion/index.html).
- El prototipo web que usa las librerías reales del video está en [web-prototype/README.md](web-prototype/README.md); se ejecuta con `pnpm` y todavía no está conectado al servidor WinForms. Su interfaz fue rediseñada con identidad propia («Bahía de señal»): el sistema visual está en [DESIGN.md](DESIGN.md), los hechos de producto en [PRODUCT.md](PRODUCT.md) y el contrato de la superficie en [.impeccable/surfaces/web-prototype.md](.impeccable/surfaces/web-prototype.md).
- La marca nueva es **«Emisora»**: una V de cable de parcheo con dos terminales y arcos de emisión, palabra «VibeDLNA» en Chivo 800 e icono naranja. Está integrada en el prototipo web y en los iconos y la barra de título de la app WinForms. El kit completo (SVG, PNG, ICO, hoja de marca y reglas) está en [brand/README.md](brand/README.md); el mockup antiguo conserva todavía el icono anterior.
