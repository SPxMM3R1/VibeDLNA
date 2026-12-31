# Capturas · app nativa Rust + Slint v0.1.1 (1180 × 690)

Capturas de la app nativa **0.1.1**, con la **barra de título integrada en la cabecera** y el
servidor DLNA/UPnP conectado. Ya no hay barra de título nativa de Windows: la cabecera de 64 px
es la barra de título (arrastre con `WindowMoveArea`) y lleva a la derecha los controles
minimizar, maximizar/restaurar y cerrar. El renderer por defecto es el **software** de Slint.

| Archivo | Qué muestra |
|---|---|
| `fase-2-biblioteca-oscuro.png` | **Inicio**, tema oscuro: cabecera con logo Emisora, «VibeDLNA», versión `0.1.1`, «EMISORA · BIBLIOTECA LOCAL», chip `SERVIDOR EN LÍNEA`, botón `CAMBIAR TEMA` y controles minimizar/maximizar/cerrar; barra de navegación de cinco pestañas (`INICIO` activo) con «Buscar o ejecutar · Ctrl K»; biblioteca con 3 carpetas y 12 medios sintéticos; servidor DLNA activo en `http://192.168.3.222:18210` (puerto QA); titular «BIBLIOTECA AL AIRE», **DETENER SERVIDOR** y **REESCANEAR**; panel «Fase 5 · release 0.1.1 publicada» con «Servidor DLNA/UPnP» e «Interfaz nativa» en curso y «Tareas de Windows» pendiente («Quedan PC limpio y firma»). |
| `fase-2-biblioteca-claro.png` | La misma pantalla y estado en tema claro; la bahía de instrumentos sigue oscura y los controles de ventana se adaptan al tema. |
| `fase-2-sin-carpetas.png` | Inicio sin carpetas, también con la barra integrada: chip `SIN SERVIDOR`, **INICIAR SERVIDOR** deshabilitado, pista `AÑADE CARPETAS PRIMERO` y las indicaciones para añadir una carpeta en la pestaña Carpetas o con `--media`. |
| `fase-2-ventana-titulo.png` | Recorte de 1180 × 64 px de la **barra de título integrada** (cabecera de la app): logo, «VibeDLNA», versión 0.1.1, EMISORA · BIBLIOTECA LOCAL, estado del servidor, «CAMBIAR TEMA» y controles minimizar/maximizar/cerrar. Se obtiene de la captura de Inicio en oscuro; ya no es una captura de la barra nativa de Windows. |
| `fase-3-actividad-oscuro.png` | **Actividad**, tema oscuro: registro de la sesión con **9 movimientos** reales (renderer software, App lista, inicio del servidor, dos carpetas abiertas, reproducción, 416 y biblioteca actualizada), píldoras de filtro, búsqueda y contador `9 MOVIMIENTOS`. |
| `fase-3-actividad-claro.png` | La misma pantalla en tema claro. |
| `fase-3-reproductores-oscuro.png` | **Reproductores**, tema oscuro: «Vistos en la red» (VibeDLNA Player · Hisense 65A6 «Viendo» y VLC 3.18.0 «hace un momento») y «Seguir viendo» (`clip-real`, 50 %, barra de avance), con `EN VIVO · SE ACTUALIZA CADA 2 S`. |
| `fase-3-reproductores-claro.png` | La misma pantalla en tema claro. |
| `fase-3-carpetas-oscuro.png` | **Carpetas**, tema oscuro: panel COMPARTIDAS con Películas y Fotos (ruta real de QA, conteos, tamaño, chip `LISTA`, botones `QUITAR`), contador `2 EN LA TV` y botón `AÑADIR CARPETA`; panel QUÉ SE COMPARTE con Vídeo, Música, Imágenes y «Detectar cambios solo» encendidos. |
| `fase-3-carpetas-claro.png` | La misma pantalla en tema claro. |
| `fase-3-opciones-oscuro.png` | **Opciones**, tema oscuro: columna izquierda con «Nombre en la TV» (`VibeDLNA - Salón` + `APLICAR`), «Dirección» con la URL real de QA (`http://192.168.3.222:18210`, subtítulo de puerto fijo 8210) y «Compartir al abrir la app» encendido; debajo, sección **ACTUALIZACIONES** con «VibeDLNA 0.1.1», estado «Sin revisar todavía.» y botón `Buscar ahora`; columna derecha con la tarjeta **WINDOWS** («Abrir con Windows» apagado, «Cerrar la ventana la deja en la bandeja» encendido, «Evitar que el PC se suspenda mientras alguien ve algo» apagado y sus notas) y ACERCA DE con versión 0.1.1, ruta de datos y la nota de que bandeja, inicio, energía, actualizador e instalador ya funcionan; la release v0.1.1 está publicada y quedan PC limpio y firma. |
| `fase-3-opciones-claro.png` | La misma pantalla en tema claro. |
| `fase-3-paleta-oscuro.png` | **Paleta de comandos**, tema oscuro: tarjeta centrada de 640 px sobre fondo atenuado (la cabecera queda cubierta), buscador enfocado («Buscar una sección o acción…»), 11 comandos (`Inicio` seleccionado con barra naranja; Carpetas, Reproductores, Actividad, Opciones, Detener servidor, Reescanear biblioteca, Copiar dirección, Añadir carpeta, Cambiar a tema claro y Buscar actualizaciones), grupos a la derecha, tarjeta centrada por alto dinámico y pie «FLECHAS ELEGIR · ENTER EJECUTAR · ESC CERRAR» con `11 COMANDOS`. |
| `fase-3-paleta-claro.png` | La misma pantalla en tema claro. |

## Cómo se obtuvieron

- Las **13 capturas de cliente** son del **framebuffer real de la app** (backend winit de Slint,
  renderer software), tomadas con `VIBEDLNA_RS_QA_SNAPSHOT` (compilación `--features qa`) y la
  ventana fuera de pantalla (`VIBEDLNA_RS_QA_OFFSCREEN=1`; el snapshot la aparta
  automáticamente). El recorte de la barra (`fase-2-ventana-titulo.png`, 1180 × 64) se obtiene
  de `fase-2-biblioteca-oscuro.png` con Pillow. No se abrió ninguna ventana visible ni se tocó
  `%APPDATA%` real. La QA build usó `VIBEDLNA_RS_QA_SECTION` (0 Inicio, 1 Reproductores,
  2 Actividad, 3 Carpetas, 4 Opciones) y esperas de 6500 ms (Inicio), 6500 ms (Carpetas),
  4000 ms (Opciones), 3500 ms (Paleta), 9000 ms (Actividad) y 8000 ms (Reproductores). La
  paleta se abrió con `VIBEDLNA_RS_QA_PALETTE=1`; en pruebas aparte se fijó
  `VIBEDLNA_RS_QA_PALETTE_QUERY=car` y `zzz`.
- **Renderer y OSD**: desde la ronda 18 la app selecciona el renderer **software** de winit por
  defecto; el log de la sesión muestra «Interfaz: renderer software activo (sin OpenGL).» y la
  captura de Actividad lo incluye como primer movimiento. El OSD «NORMAL» que el entorno de este
  equipo pinta sobre ventanas OpenGL no forma parte de la app y queda fuera de las capturas;
  `SLINT_BACKEND` permite forzar otro backend si se necesita.
- **Puerto QA**: para que las capturas no chocaran con una app VibeDLNA instalada y en marcha en
  el puerto 8210, los fixtures usaron el puerto **18210** (configurable en `settings.json`). La
  app y el contrato conservan el puerto 8210 por defecto; el pie «UUIP Y PUERTO 8210 SE
  CONSERVAN» sigue siendo el del producto. Por eso las capturas muestran `192.168.3.222:18210`.
- **Inicio** usa una biblioteca sintética (archivos de ceros con extensiones reales, no
  reproducibles ni datos del usuario) y una configuración de WinForms simulada en
  `D:\VibeDLNA-QA\appdata-*\VibeDLNA\settings.json`, importada de verdad a la carpeta nativa
  (pie «configuración importada de WinForms»). El estado vacío arranca sin configuración
  («configuración nueva») con el nombre de equipo de QA «Salon».
- **Actividad y Reproductores** usan una biblioteca real de QA (`clip-real.mp4` H.264/AAC de
  1 s, `paisaje.jpg` 640×360 y `cuadrado.png` 400×400, copiados de los fixtures de pruebas) y
  un `settings.json` nativo con esa carpeta y `autoStartServer: true`. Durante la captura se
  enviaron peticiones HTTP reales al puerto 18210: `Browse` de `R:0` con UA de VLC 3.18.0,
  `Browse` de `R:0` con UA de VibeDLNA Player 2.0 (Hisense 65A6, id `4F1CA92E`), un `GET` con
  `Range: bytes=14000-28142` de `clip-real.mp4` (206) y un rango imposible
  (`bytes=999999999-`, 416). En la captura de Actividad, además, se cambió el mtime de
  `paisaje.jpg` para disparar el auto-rescan («Biblioteca DLNA actualizada.») sin añadir
  elementos a la biblioteca. La captura de Reproductores se tomó en un arranque posterior,
  con la actividad ya persistida en `seguir-viendo.json` y `reproductores.json`.
- **Carpetas y Opciones** usan la misma biblioteca y configuración nativa de QA
  (`appdata-r7-dark`/`appdata-r7-light`, con Películas y Fotos), sin actividad HTTP añadida:
  la foto de Carpetas se tomó con `section 3` y 6500 ms de espera para que el escaneo inicial
  terminara y ambas filas mostraran `LISTA`; la de Opciones, con `section 4` y 4000 ms, ya con
  el servidor activo para que apareciera la dirección real de QA. La captura de Carpetas se
  hizo antes de las de Actividad/Reproductores, para que la lista siguiera teniendo exactamente
  dos carpetas. La de Opciones se tomó con la tarjeta WINDOWS: «Abrir con Windows» aparece
  apagado porque la captura corre en QA con el registro redirigido a una clave vacía; «Cerrar
  la ventana la deja en la bandeja» está encendido y «Evitar que el PC se suspenda…» apagado,
  como los ajustes de ejemplo. La bandeja no se muestra en las capturas (QA offscreen la omite).
- **Paleta de comandos** usa la misma configuración de QA (`appdata-r7-*`) con el servidor
  activo y 3500 ms de espera: la captura se toma con la paleta abierta por
  `VIBEDLNA_RS_QA_PALETTE=1`, sin consulta, de modo que se ve el catálogo completo y «Detener
  servidor» (título dependiente del estado). El buscador aparece enfocado y la primera fila
  seleccionada.
- Las capturas de Actividad y Reproductores muestran `%APPDATA%\VibeDLNA-rs\VibeDLNA.log`
  como ruta simbólica del registro y las rutas de QA `D:\VibeDLNA-QA\media-r7\...`; el
  registro real de esas sesiones quedó en `D:\VibeDLNA-QA\appdata-r7-*\VibeDLNA-rs\VibeDLNA.log`.
  Toda la carpeta `D:\VibeDLNA-QA`, la caché redirigida con `VIBEDLNA_RS_CACHE_DIR` y los
  datos de QA se borraron después; no se tocó `%APPDATA%` ni `%LOCALAPPDATA%` reales ni la app
  instalada del usuario.
- **Ronda 18 (barra de título integrada y renderer software)**: se regeneraron las 13 capturas
  de cliente y el recorte de cabecera para reflejar la versión 0.1.1, la barra de título propia
  (sin barra nativa) y los textos de release. Se revisaron visualmente en oscuro y claro. Las
  verificaciones de comportamiento de la ronda 18 están en `MIGRACION_RUST.md` y
  `vibedlna-r18-window-e2e.log`.
- Historial de verificaciones de interfaz que respaldan las capturas: ronda 7 (filtro de
  Actividad con clic Win32 y barra de desplazamiento con 15 reproductores/14 entradas); ronda 9
  (paleta y teclado: botón, Ctrl+K, flechas, PageUp/PageDown, Intro, Escape, clic fuera, tecleo
  «detener» y retorno de foco); ronda 10 (tareas de Windows, bandeja, `--minimized`, energía);
  ronda 11 (actualizador y portapapeles); ronda 14 (arrastre de barras y tema del sistema en
  vivo); ronda 15 (Tab/Mayús+Tab con Espacio/Intro y anillo de foco). El detalle de cada una está
  en `MIGRACION_RUST.md` §8 y §10.
- La barra de título integrada usa `WindowMoveArea` (arrastre nativo) y
  `resize-border-width` para redimensionar por los bordes; los controles son `WindowButton`
  (minimizar, maximizar/restaurar y cerrar) con foco y activación por Espacio/Intro. El botón de
  cerrar aplica la misma lógica que el cierre nativo (ocultar a bandeja o salir). El icono de
  maximizar/restaurar sigue el estado `Window.maximized`. El doble clic sobre la cabecera no
  maximiza: para eso está el botón dedicado.
- El ancho mínimo (1080 × 690) se comprobó en la fase 1 con `qa_render --width 1080 --height
  690`; con la barra de navegación añadida, las capturas de 1180 × 690 se revisaron
  visualmente en ambos temas.
- Para nuevas capturas, `qa-capture.ps1` redirige SSDP y la caché de miniaturas a `%TEMP%`;
  los scripts de captura deben usar `--data-dir` o `VIBEDLNA_RS_CACHE_DIR` para no tocar
  `%LOCALAPPDATA%` real. Su clic de reescaneo apunta a `y = 192` con el layout actual.
