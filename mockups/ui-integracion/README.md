# Mockup · Integración de UI

Recreación interactiva de la interfaz de VibeDLNA con las tres capas del video de referencia (fundamentos, especialistas e identidad). Acompaña a la implementación real en WinForms; no es la app.

Para la versión con las librerías reales instaladas (React, shadcn/ui sobre Radix, cmdk, Sonner, NumberFlow y Magic UI), rediseñada con identidad propia («Bahía de señal»), ver [`web-prototype/`](../../web-prototype/README.md).

## Abrir

Abre **`index.html`** en un navegador moderno (Chrome o Edge). Funciona desde disco, sin servidor ni dependencias externas.

- La primera sección muestra la ventana de la app en Inicio, con datos de ejemplo.
- La página incluye abajo las tres capas explicadas y seis capturas reales de la aplicación.
- Los datos de la ventana son sintéticos. Las capturas de `assets/` son de la app real en el entorno de desarrollo aislado (`VIBEDLNA_DEV=1`).

## Probar

- **Ctrl K** o **Buscar o ejecutar** abre la paleta; **Esc** o **Ctrl K** la cierran.
- Escribe **car**, **servidor**, **tema** o **zzzz** para ver filtrado, ranking y estado vacío.
- **↑ / ↓** mueven la selección; **Enter** ejecuta; el clic también funciona.
- Los comandos navegan, encienden o apagan el servidor, copian la dirección, agregan una carpeta o cambian el tema.
- En **Carpetas**, los interruptores se manejan con teclado; no se puede apagar el último tipo de medio.
- En **Actividad**, los filtros y el buscador filtran el registro.
- Cambia el tema desde la barra de título o con el botón exterior.
- El botón de encendido y las cifras animadas muestran el cambio de estado del servidor.

Son estados de ejemplo: no se guarda nada ni se toca la instalación real.

## Capturas estáticas

| Archivo | Contenido |
|---|---|
| `preview-oscuro.png` | Ventana con la paleta abierta, tema oscuro (1244 × 784). |
| `preview-claro.png` | Ventana con la paleta filtrada por «servidor», tema claro. |
| `preview-pagina-completa.png` | Página completa del mockup a 1440 px de ancho. |
| `preview-inicio.png`, `preview-inicio-claro.png` | Ventana en Inicio, en ambos temas. |

Las rutas `index.html#preview-palette`, `#preview-palette-light`, `#preview-inicio` y `#preview-inicio-light` activan el modo captura, que oculta la presentación y deja solo la ventana.

## Archivos

- `index.html`, `styles.css`, `app.js`: estructura, estilos y comportamiento del mockup.
- `assets/`: icono de la app y capturas reales de la implementación.

El mockup se verificó con Chrome headless: 41 comprobaciones de teclado, filtrado, navegación, tema, avisos, foco y estados; además, la página completa y la vista móvil a 390 px no tienen desbordamiento horizontal.
