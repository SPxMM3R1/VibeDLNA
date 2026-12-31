# VibeDLNA · Marca «Emisora»

Identidad nueva, diseñada desde cero el 2026-12-30 a petición del usuario («el logo se va mal, diséñalo de 0»). Sustituye al icono de cámara neón anterior en el prototipo web y en la app WinForms (ejecutable, instalador, ventana, bandeja y barra de título). El mockup antiguo conserva todavía el icono anterior.

Hoja de marca: [`vibedlna-brand-sheet.png`](vibedlna-brand-sheet.png).

## La idea

**Una V que es un cable de parcheo.** Dos terminales redondeados marcan la entrada (el PC) y la salida (la TV); del terminal derecho salen dos arcos de emisión. La V es el cable, y los arcos son la señal que sale de casa. Es coherente con «Bahía de señal» y no depende de una cámara, una nube ni un triángulo de reproducción genérico.

La palabra es **«VibeDLNA»** en caja baja, Chivo ExtraBold (800), con tracking negativo (-0.022em). No lleva caja en la interfaz: el símbolo va suelto y hereda el color del texto (crema sobre grafito, tinta sobre esmalte, tinta sobre naranja). La caja naranja se reserva para el icono de app y el favicon.

## Archivos

| Archivo | Uso |
|---|---|
| `vibedlna-symbol.svg` | Símbolo vectorial en tinta, fondo transparente. |
| `vibedlna-symbol-cream.svg` | Símbolo vectorial en crema, para fondos oscuros. |
| `vibedlna-symbol-orange.svg` | Símbolo vectorial en naranja de señal. |
| `vibedlna-icon.svg` | Icono de app: caja naranja redondeada con el símbolo en tinta. |
| `vibedlna-icon.ico` | Icono de Windows multirresolución (16 a 256 px) con la caja naranja redondeada; es el que usa el ejecutable. |
| `vibedlna-icon-rounded-512.png` | Icono redondeado a 512 px con transparencia, renderizado desde el SVG. |
| `vibedlna-icon-dark.svg` | Variante de icono: caja tinta con símbolo naranja. |
| `vibedlna-icon-square.svg` | Icono a sangre (sin esquinas redondeadas) para sistemas operativos que aplican su propia máscara. |
| `vibedlna-icon-16.png` … `vibedlna-icon-512.png` | Icono de app a sangre en 16, 32, 48, 64, 96, 128, 180, 256 y 512 px. |
| `vibedlna-lockup-light-bg.svg` | Bloque horizontal vectorial en tinta, con la palabra trazada a curvas, para fondos claros. |
| `vibedlna-lockup-dark-bg.svg` | Bloque horizontal vectorial en crema, con la palabra trazada a curvas, para fondos oscuros. |
| `vibedlna-lockup-signal-bg.svg` | Bloque horizontal vectorial en tinta para fondos naranja. |
| `vibedlna-lockup-light-bg.png` | Bloque horizontal en tinta, transparente, para fondos claros. 861 × 283 px. |
| `vibedlna-lockup-dark-bg.png` | Bloque horizontal en crema, transparente, para fondos oscuros. 861 × 283 px. |
| `vibedlna-lockup-signal-bg.png` | Bloque horizontal en tinta, transparente, para fondos naranja. 861 × 283 px. |
| `vibedlna-brand-sheet.png` | Hoja de marca: símbolo, bloque, icono, color, tipografía y reglas. |

Implementación en el prototipo web:

- `web-prototype/src/components/brand.tsx`: componente `BrandMark` (SVG con `currentColor`).
- Cabecera y nodo del servidor en `web-prototype/src/components/chrome.tsx` y `src/components/pages/overview-page.tsx`.
- `web-prototype/public/favicon.svg`, `favicon-32.png` y `apple-touch-icon.png`.

Implementación en la app WinForms:

- `AppIcon.cs`: dibuja el icono de app con GDI+ (caja naranja redondeada y símbolo en tinta) para ventana y bandeja, y expone `DrawMark` para dibujar el símbolo sin caja en la barra de título.
- `MainForm.cs`: la barra de título dibuja `DrawMark` a 22 px en el color de texto del tema; el nombre «VibeDLNA» ya estaba en caja baja.
- `Assets/VibeDLNA.ico`: icono multirresolución del ejecutable y del instalador (`VibeDLNA.csproj` e `installer/VibeDLNA.iss`).

Implementación en la app nativa Rust + Slint (fase 1):

- `rust/vibedlna-app/assets/symbol.svg`: símbolo monocromo en la cabecera (`colorize: Theme.ink`).
- `rust/vibedlna-app/assets/app-icon.svg`: icono de la ventana (barra de título y tareas).
- `rust/vibedlna-app/assets/app.ico` y `app.rc`: icono multirresolución y versión incrustados en el `.exe` con `windres`.
- `rust/vibedlna-app/ui/app.slint`: la palabra «VibeDLNA» en Chivo 800 de 23 px junto al símbolo de 32 px; `ui/app.slint` importa las fuentes Chivo/OFL de `rust/vibedlna-app/fonts/`.
- Capturas de la fase 1 en `rust/screenshots/`.

## Color

- **Señal** `#F05A2F`: caja del icono y usos de emisión/acción del sistema.
- **Tinta** `#17130F`: símbolo y texto sobre fondos claros y sobre señal.
- **Crema** `#F2F3ED`: símbolo y texto sobre grafito.
- **Grafito** `#151816`: chasis oscuro.

El símbolo es monocromo: toma el color del contexto, nunca dos colores a la vez.

## Reglas de uso

- **Monocromo, sin caja en la interfaz.** En la cabecera va suelto, seguido de «VibeDLNA» y la versión. La caja naranja es solo para icono de app y favicon.
- **Área de respeto:** alrededor del símbolo, deja libre el alto de un terminal (≈ 14 % del alto total). En el bloque horizontal, la misma medida respecto al borde de la marca.
- **Tamaños mínimos:** símbolo 20 px en pantalla; bloque horizontal 150 px de ancho; icono 16 px.
- **No** se añade contorno, sombra, degradado, rotación, estiramiento ni fondo decorativo. El símbolo no se usa como viñeta, patrón ni marca de agua.
- **No** se reconstruye la palabra con otra tipografía ni se cambia a mayúsculas sostenidas en la marca.
- **No** se coloca el icono naranja sobre naranja ni se cambia el color del símbolo dentro de la caja.

## Producción

Geometría vectorial propia sobre una retícula de 64 unidades: cable `M9 22 24 54 39 23` con trazo 7.2, terminales de radio 4.6 en (9,22) y (39,23), y dos arcos de radio 12 y 19 centrados en el terminal derecho con trazo 4.4. La palabra se compone con Chivo Variable 800 (tracking -0.022em) y se trazó a curvas para los bloques SVG; los PNG se rasterizaron desde los SVG/HTML reales con Chrome headless y se ajustaron con Pillow; las capturas y la hoja de marca son renders reales, no montajes.

## Estado

- **Prototipo web:** integrado y verificado (cabecera, nodo del servidor, favicon, icono de app y capturas).
- **App WinForms:** integrada y verificada (icono del ejecutable e instalador, iconos de ventana y bandeja, barra de título, build y 118 pruebas correctas).
- **App nativa Rust + Slint (fase 1):** integrada y verificada (símbolo en cabecera, icono de ventana y del ejecutable; capturas en `rust/screenshots/`). Sin servidor DLNA todavía.
- **Mockup anterior:** conserva el icono anterior; portarlo queda pendiente. No se probó un instalador generado en esta pasada.
