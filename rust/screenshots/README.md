# Capturas · app nativa Rust + Slint (1180 × 690)

Capturas de la app nativa con el servidor DLNA/UPnP conectado y la navegación de la fase 3,
cliente de 1180 × 690 px:

| Archivo | Qué muestra |
|---|---|
| `fase-2-biblioteca-oscuro.png` | **Inicio**, tema oscuro: barra de navegación de cinco pestañas (`INICIO` activo) con el botón «Buscar o ejecutar · Ctrl K» a la derecha, biblioteca con 3 carpetas y 12 medios sintéticos, servidor DLNA activo en `http://192.168.3.222:8210`, chip `SERVIDOR EN LÍNEA`, titular «BIBLIOTECA AL AIRE», **DETENER SERVIDOR** y **REESCANEAR**; panel «Fase 5 · release 0.1.0 publicada» con «Servidor DLNA/UPnP» e «Interfaz nativa» en curso y «Tareas de Windows» pendiente («Quedan PC limpio y firma»). |
| `fase-2-biblioteca-claro.png` | La misma pantalla y estado en tema claro; la bahía de instrumentos sigue oscura. |
| `fase-2-sin-carpetas.png` | Inicio sin carpetas: chip `SIN SERVIDOR`, **INICIAR SERVIDOR** deshabilitado, pista `AÑADE CARPETAS PRIMERO` y las indicaciones para añadir una carpeta en la pestaña Carpetas o con `--media`. |
| `fase-2-ventana-titulo.png` | Recorte de la barra de título nativa de Windows con el icono Emisora y el título «VibeDLNA — Fase 2» (capturado de la ventana real). |
| `fase-3-actividad-oscuro.png` | **Actividad**, tema oscuro: registro de la sesión con 8 movimientos reales (App lista, inicio del servidor, dos carpetas abiertas, reproducción, 416 y biblioteca actualizada), píldoras de filtro, búsqueda y contador `8 MOVIMIENTOS`. |
| `fase-3-actividad-claro.png` | La misma pantalla en tema claro. |
| `fase-3-reproductores-oscuro.png` | **Reproductores**, tema oscuro: «Vistos en la red» (VibeDLNA Player · Hisense 65A6 «Viendo» y VLC 3.18.0 «hace un momento») y «Seguir viendo» (`clip-real`, 50 %, barra de avance), con `EN VIVO · SE ACTUALIZA CADA 2 S`. |
| `fase-3-reproductores-claro.png` | La misma pantalla en tema claro. |
| `fase-3-carpetas-oscuro.png` | **Carpetas**, tema oscuro: panel COMPARTIDAS con Películas y Fotos (ruta real de QA, conteos, tamaño, chip `LISTA`, botones `QUITAR`), contador `2 EN LA TV` y botón `AÑADIR CARPETA`; panel QUÉ SE COMPARTE con Vídeo, Música, Imágenes y «Detectar cambios solo» encendidos. |
| `fase-3-carpetas-claro.png` | La misma pantalla en tema claro. |
| `fase-3-opciones-oscuro.png` | **Opciones**, tema oscuro: columna izquierda con «Nombre en la TV» (`VibeDLNA - Salón` + `APLICAR`), «Dirección» con la URL real y «Compartir al abrir la app» encendido; debajo, sección **ACTUALIZACIONES** con «VibeDLNA 0.1.0», estado «Sin revisar todavía.» y botón `Buscar ahora`; columna derecha con la tarjeta **WINDOWS** («Abrir con Windows» apagado, «Cerrar la ventana la deja en la bandeja» encendido, «Evitar que el PC se suspenda mientras alguien ve algo» apagado y sus notas) y ACERCA DE con versión 0.1.0, ruta de datos y la nota de que bandeja, inicio, energía, actualizador e instalador ya funcionan; la release v0.1.0 está publicada y quedan PC limpio y firma. |
| `fase-3-opciones-claro.png` | La misma pantalla en tema claro. |
| `fase-3-paleta-oscuro.png` | **Paleta de comandos**, tema oscuro: tarjeta centrada de 640 px con buscador enfocado («Buscar una sección o acción…»), 11 comandos (`Inicio` seleccionado con barra naranja; Carpetas, Reproductores, Actividad, Opciones, Detener servidor, Reescanear biblioteca, Copiar dirección, Añadir carpeta, Cambiar a tema claro y Buscar actualizaciones), grupos a la derecha, tarjeta centrada por alto dinámico y pie «FLECHAS ELEGIR · ENTER EJECUTAR · ESC CERRAR» con `11 COMANDOS`. |
| `fase-3-paleta-claro.png` | La misma pantalla en tema claro. |

## Cómo se obtuvieron

- Todas las capturas de cliente son del **framebuffer real de la app** (backend winit de
  Slint), tomadas con `VIBEDLNA_RS_QA_SNAPSHOT` (compilación `--features qa`) y la ventana
  fuera de pantalla (`VIBEDLNA_RS_QA_OFFSCREEN=1`; el snapshot la aparta automáticamente).
  No se abrió ninguna ventana visible ni se tocó `%APPDATA%` real. La QA build usó
  `VIBEDLNA_RS_QA_SECTION` (0 Inicio, 1 Reproductores, 2 Actividad, 3 Carpetas, 4 Opciones) y
  `VIBEDLNA_RS_QA_SNAPSHOT_DELAY_MS=7500/6500` para que las pantallas de fase 3 tuvieran
  actividad real antes de la captura. Para la paleta se usó `VIBEDLNA_RS_QA_PALETTE=1` (con
  sección 0 y 2600 ms); en pruebas aparte se fijó `VIBEDLNA_RS_QA_PALETTE_QUERY=car` (2 de 9
  comandos, «Carpetas» seleccionada) y `zzz` (0 de 9 y estado «Sin resultados para «zzz»»).
- Para todas se activó `VIBEDLNA_RS_QA_NO_SSDP=1`: la app arrancó **el servidor HTTP real**
  en el puerto 8210 con la configuración de ejemplo, pero sin emitir anuncios SSDP. La
  dirección visible en la portada es la IPv4 local real del equipo de pruebas y el chip
  `SERVIDOR EN LÍNEA` refleja que el servidor está escuchando.
- **Inicio** usa una biblioteca sintética (archivos de ceros con extensiones reales, no
  reproducibles ni datos del usuario) y una configuración de WinForms simulada en
  `D:\VibeDLNA-QA\appdata-*\VibeDLNA\settings.json`, importada de verdad a la carpeta nativa
  (pie «configuración importada de WinForms»). El estado vacío arranca sin configuración
  («configuración nueva») con el nombre de equipo de QA «Salon».
- **Actividad y Reproductores** usan una biblioteca real de QA (`clip-real.mp4` H.264/AAC de
  1 s, `paisaje.jpg` 640×360 y `cuadrado.png` 400×400, copiados de los fixtures de pruebas) y
  un `settings.json` nativo con esa carpeta y `autoStartServer: true`. Durante la captura se
  enviaron peticiones HTTP reales: `Browse` de `R:0` con UA de VLC 3.18.0, `Browse` de `R:0`
  con UA de VibeDLNA Player 2.0 (Hisense 65A6, id `4F1CA92E`), un `GET` con
  `Range: bytes=14000-28142` de `clip-real.mp4` (206) y un rango imposible
  (`bytes=999999999-`, 416). En la captura de Actividad, además, se cambió el mtime de
  `paisaje.jpg` para disparar el auto-rescan («Biblioteca DLNA actualizada.») sin añadir
  elementos a la biblioteca. La captura de Reproductores se tomó en un arranque posterior,
  con la actividad ya persistida en `seguir-viendo.json` y `reproductores.json`.
- **Carpetas y Opciones** usan la misma biblioteca y configuración nativa de QA
  (`appdata-r7-dark`/`appdata-r7-light`, con Películas y Fotos), sin actividad HTTP añadida:
  la foto de Carpetas se tomó con `section 3` y 5500 ms de espera para que el escaneo inicial
  terminara y ambas filas mostraran `LISTA`; la de Opciones, con `section 4` y 2800 ms, ya con
  el servidor activo para que la dirección real apareciera. La captura de Carpetas se hizo
  antes de las de Actividad/Reproductores, para que la lista siguiera teniendo exactamente
  dos carpetas.
  La de Opciones se tomó con la tarjeta WINDOWS: «Abrir con Windows» aparece apagado porque la
  captura corre en QA con el registro redirigido a una clave vacía; «Cerrar la ventana la deja
  en la bandeja» está encendido y «Evitar que el PC se suspenda…» apagado, como los ajustes de
  ejemplo. La bandeja no se muestra en las capturas (QA offscreen la omite).
- **Paleta de comandos** usa la misma configuración de QA (`appdata-r7-*`) con el servidor
  activo: la captura se toma con la paleta abierta por `VIBEDLNA_RS_QA_PALETTE=1`, sin
  consulta, de modo que se ve el catálogo completo y «Detener servidor» (título dependiente
  del estado). El buscador aparece enfocado (subrayado naranja) y la primera fila
  seleccionada. Las capturas no incluyen la ventana del sistema ni el OSD del entorno.
- Las capturas de Actividad y Reproductores muestran `%APPDATA%\VibeDLNA-rs\VibeDLNA.log`
  como ruta simbólica del registro y las rutas de QA `D:\VibeDLNA-QA\media-r7\...`; el
  registro real de esas sesiones quedó en `D:\VibeDLNA-QA\appdata-r7-*\VibeDLNA-rs\VibeDLNA.log`.
  Toda la carpeta `D:\VibeDLNA-QA`, la caché redirigida con `VIBEDLNA_RS_CACHE_DIR` y los
  datos de QA se borraron después; no se tocó `%APPDATA%` ni `%LOCALAPPDATA%` reales.
- Verificaciones adicionales de la ronda 7 (QA build, ventana offscreen): clic real Win32 en
  la píldora «Errores» → 1 fila de 7 y contador `1 DE 7`; Reproductores con el servidor
  detenido (`autoStartServer: false`) → datos guardados, sin «Viendo» y con
  `SERVIDOR DETENIDO · ÚLTIMOS DATOS GUARDADOS`; lista con 15 reproductores y 14 entradas de
  «Seguir viendo» → filas compactas y barra de desplazamiento visible. Detalle en
  `MIGRACION_RUST.md` §8 y §10.
- Verificaciones de la ronda 9 (QA build y release, ventana offscreen, consola oculta): E2E
  real de la paleta y el teclado (botón, Ctrl+K, flechas, PageDown, Intro, Escape, clic fuera,
  tecleo «detener» y restauración de foco con flechas en la navegación), E2E de ajustes,
  filtro «Servidor» en Actividad tras pulsar «Todo» y tres flechas derecha con filas
  compactas, y regresiones de log/rotación, botones, metadatos, actividad y espera de
  carpetas. Detalle en `MIGRACION_RUST.md` §8 y §10.
- Verificaciones de la ronda 10 (QA build y release, ventana offscreen, consola oculta, con
  la bandeja activada solo en las pruebas de bandeja y el registro redirigido a claves de
  prueba): instancia única y liberación del mutex; «Abrir con Windows» escribe/borra
  `VibeDLNA-rs` en la clave de prueba y el registro manda al reabrir; cierre a bandeja con
  proceso y HTTP vivos; arranque `--minimized` sin ventana visible y sirviendo; cierre limpio
  con `minimizeToTray=false`; protección de energía activada por reproducción real y liberada
  al detener el servidor; interruptor de Opciones; y regresiones de paleta, ajustes, log,
  botones, metadatos, actividad y espera de carpetas. Detalle en `MIGRACION_RUST.md` §8 y §10.
- Verificaciones de la ronda 11 (QA build y release final, ventana offscreen, consola oculta):
  mock Python en 127.0.0.1:18311 con release `v0.2.0`, asset WinForms no compatible y
  redirect 302; `app.updates` por paleta y auto-comprobación al abrir Opciones; `server.copy`
  con el portapapeles desviado a archivo (URL exacta); instalación completa sobre una copia
  del release en `D:\VibeDLNA-QA` con verificación de tamaño/SHA-256, extracción ZIP,
  reemplazo por un ejecutable GUI de prueba, relanzamiento verificado por marca, puerto
  libre y carpeta temporal limpia; consulta real HTTPS a la API de GitHub (`v1.1.1` de
  WinForms rechazada por no tener asset nativo) y 404 del mock; regresiones de paleta,
  tareas de Windows, ajustes, log, botones, metadatos, actividad y espera de carpetas.
  Detalle en `MIGRACION_RUST.md` §8 y §10.
- Verificaciones de la ronda 14 (QA build, ventana offscreen): el arrastre con ratón de la barra
  de desplazamiento en los dos paneles de Reproductores movió las listas (de «Sala 13» a «Sala 6»
  arriba, pulgares al final); el tema del sistema se cambió en vivo de oscuro a claro con una
  clave de registro de prueba, y un tema explícito dejó de seguir al sistema. Las capturas
  estáticas de `rust/screenshots/` no cambiaron porque el pulgar en reposo conserva tamaño y
  posición. Detalle en `MIGRACION_RUST.md` §8 y §10.
- Verificaciones de la ronda 15 (QA build, ventana offscreen): Tab/Mayús+Tab con Espacio/Intro
  en Opciones (botón de tema, mantener despierto, cerrar a bandeja, abrir con Windows con
  registro redirigido, Buscar ahora y compartir al abrir; vuelta atrás con Tab + Mayús+Tab). El
  anillo de foco se capturó en QA (`r15-focus-theme.png`, `r15-focus-toggle.png`); las 14
  capturas de `rust/screenshots/` no cambian. Detalle en `MIGRACION_RUST.md` §8 y §10.
- El recorte de la barra de título viene de una captura `PrintWindow` de la ventana real
  (ronda 2). En este equipo, las ventanas OpenGL de Slint (también una prueba mínima y la
  build release) muestran un OSD `NORMAL` en la esquina superior derecha ajeno a la app;
  queda fuera de este recorte y no se incluye en las capturas de cliente.
- Las **catorce** capturas (Inicio, Carpetas, Reproductores, Actividad, Opciones y paleta en
  ambos temas, más Inicio vacío y recorte de título) están al día. En la **ronda 11**
  (31-12-2026) se regeneraron **Inicio**, **Opciones** y **paleta** con la sección
  ACTUALIZACIONES, los 11 comandos y el alto dinámico; en la **ronda 12** se regeneraron de
  nuevo **Inicio** y **Opciones** al añadirse el instalador y el empaquetado; en la **ronda 17**
  se regeneraron **Inicio** (oscuro, claro y vacío; panel «Fase 5 · release 0.1.0 publicada» y
  paso 5 «Quedan PC limpio y firma») y **Opciones** (oscuro y claro; nota de Acerca de con la
  release v0.1.0 publicada). La **paleta** sigue de la ronda 11. Carpetas, Reproductores y
  Actividad vienen de la ronda 9; el recorte de título no cambió y sigue vigente. Las capturas
  de la QA build se lanzaron con la consola oculta y la ventana fuera de pantalla
  (`VIBEDLNA_RS_QA_OFFSCREEN=1`), sin ventanas en primer plano.
- El ancho mínimo (1080 × 690) se comprobó en la fase 1 con `qa_render --width 1080 --height
  690`; con la barra de navegación añadida, las capturas de 1180 × 690 se revisaron
  visualmente en ambos temas.
- Para nuevas capturas, `qa-capture.ps1` redirige SSDP y la caché de miniaturas a `%TEMP%`;
  los scripts de captura deben usar `--data-dir` o `VIBEDLNA_RS_CACHE_DIR` para no tocar
  `%LOCALAPPDATA%` real. Su clic de reescaneo apunta a `y = 192` con el layout actual.
