---
name: VibeDLNA · Bahía de señal
description: Sistema visual del prototipo web de VibeDLNA: una bahía de parcheo doméstica para ver y controlar el enlace entre el PC y la TV.
colors:
  signal-light: "#f05a2f"
  signal-dark: "#ff5c35"
  signal-ink-light: "#17130f"
  signal-ink-dark: "#180c07"
  primer-light: "#bd3b17"
  primer-dark: "#ff5c35"
  enamel-light: "#f2f3ed"
  canvas-light: "#e4e6df"
  ink-light: "#121512"
  graphite-dark: "#151816"
  room-dark: "#0d0f0e"
  ink-dark: "#edeee7"
  border-light: "#c4c8be"
  border-dark: "#2b312c"
  input-light: "#767e75"
  input-dark: "#6e7870"
  link-light: "#126a45"
  link-dark: "#86e0a8"
  warning-light: "#7e5408"
  warning-dark: "#f2b84b"
  danger-light: "#b42318"
  danger-dark: "#ff6b5e"
  well: "#090b0a"
  well-raised: "#111412"
  well-text: "#ecefe8"
  well-muted: "#9aa49b"
  well-line: "#2a302b"
typography:
  display-hero:
    fontFamily: "Chivo Variable, Segoe UI, sans-serif"
    fontSize: "78px"
    fontWeight: 800
    lineHeight: 0.88
    letterSpacing: "-0.025em"
  display-page:
    fontFamily: "Chivo Variable, Segoe UI, sans-serif"
    fontSize: "58px"
    fontWeight: 800
    lineHeight: 0.88
    letterSpacing: "-0.025em"
  body:
    fontFamily: "Chivo Variable, Segoe UI, sans-serif"
    fontSize: "13.5px"
    fontWeight: 400
    lineHeight: 1.55
    letterSpacing: "normal"
  body-small:
    fontFamily: "Chivo Variable, Segoe UI, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.55
    letterSpacing: "normal"
  panel-title:
    fontFamily: "Chivo Variable, Segoe UI, sans-serif"
    fontSize: "11px"
    fontWeight: 700
    lineHeight: 1.3
    letterSpacing: "0.11em"
  control-label:
    fontFamily: "Chivo Variable, Segoe UI, sans-serif"
    fontSize: "12px"
    fontWeight: 700
    lineHeight: 1
    letterSpacing: "0.05em"
  data:
    fontFamily: "Chivo Mono, Cascadia Mono, Consolas, monospace"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.5
    letterSpacing: "normal"
  readout:
    fontFamily: "Chivo Mono, Cascadia Mono, Consolas, monospace"
    fontSize: "34px"
    fontWeight: 600
    lineHeight: 1
    letterSpacing: "-0.035em"
rounded:
  chip: "3px"
  control: "4px"
  port: "6px"
  panel: "10px"
  dialog: "12px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  xl: "20px"
  2xl: "24px"
  3xl: "32px"
  4xl: "48px"
components:
  button-primary-light:
    backgroundColor: "{colors.primer-light}"
    textColor: "#fff8f2"
    typography: "{typography.control-label}"
    rounded: "{rounded.control}"
    padding: "12px 14px"
    height: "36px"
  button-primary-dark:
    backgroundColor: "{colors.primer-dark}"
    textColor: "{colors.signal-ink-dark}"
    typography: "{typography.control-label}"
    rounded: "{rounded.control}"
    padding: "12px 14px"
    height: "36px"
  button-well:
    backgroundColor: "{colors.well-raised}"
    textColor: "{colors.well-text}"
    typography: "{typography.control-label}"
    rounded: "{rounded.control}"
    padding: "8px 12px"
    height: "36px"
  nav-tab-active:
    backgroundColor: "{colors.signal-light}"
    textColor: "{colors.signal-ink-light}"
    typography: "{typography.panel-title}"
    rounded: "{rounded.control}"
    padding: "0 12px"
    height: "36px"
  panel:
    backgroundColor: "{colors.enamel-light}"
    textColor: "{colors.ink-light}"
    rounded: "{rounded.panel}"
    padding: "0px"
  input-field:
    backgroundColor: "{colors.canvas-light}"
    textColor: "{colors.ink-light}"
    typography: "{typography.body-small}"
    rounded: "{rounded.control}"
    padding: "0 12px"
    height: "40px"
  signal-node:
    backgroundColor: "{colors.well-raised}"
    textColor: "{colors.well-text}"
    rounded: "{rounded.port}"
    padding: "14px"
  switch-on:
    backgroundColor: "{colors.signal-light}"
    rounded: "{rounded.control}"
    width: "50px"
    height: "28px"
---

# Design System: VibeDLNA · Bahía de señal

**Alcance:** este sistema describe el prototipo web de `web-prototype/`. La app WinForms conserva su propia base visual (`Ui.cs`, `AppPalette.cs`) y no adopta estos tokens.

## Overview

**Creative North Star: "La bahía de señal"**

VibeDLNA es la bahía de parcheo de la casa: un equipo de escritorio que enruta la biblioteca del PC hacia la TV. El sistema visual toma ese mecanismo en serio y lo convierte en la interfaz. No hay un panel de administración con tarjetas flotantes; hay una banda de emisión que cambia de color cuando el servidor está al aire, una tecla física para detenerlo o encenderlo y un pozo de instrumentos donde el recorrido PC → VibeDLNA → TV se puede leer de un vistazo.

La superficie es un híbrido de chasis de grafito y esmalte gris-verde. El naranja de señal está reservado para lo que está activo o se puede accionar; el verde menta solo confirma enlaces y estados listos; el ámbar y el rojo de fallo aparecen cuando toca. Las pantallas restantes son módulos del mismo equipo: raíles con título corto en mayúsculas, divisores de una línea, puertos con la misma ficha y datos en Chivo Mono. Las tarjetas no se anidan: se separan con raíles, líneas y pozos.

**Key Characteristics:**
- Una sola banda naranja de emisión en Inicio; el resto de la pantalla es grafito o esmalte.
- Pozo de instrumentos siempre oscuro, en ambos temas, para la ruta de señal y las lecturas.
- Chivo Variable para todo el discurso y los controles; Chivo Mono solo para datos, rutas, horas y teclas.
- Controles con volumen de tecla, interruptores de balancín y puertos repetibles, no píldoras ni tarjetas redondeadas.
- El estado manda: el apagado invierte la banda, corta los cables y deja las lecturas en guiones.
- Ambos temas son acabados del mismo equipo, no dos aplicaciones distintas.
- La marca es **«Emisora»**: una V dibujada como cable de parcheo entre dos terminales, con dos arcos de emisión saliendo del terminal derecho. Símbolo monocromo sin caja; palabra «VibeDLNA» en Chivo 800; icono de app sobre naranja.

## Colors

La paleta es **commitida**: un naranja de señal ocupa la banda de emisión y las acciones primarias, sobre neutros que cambian de acabado entre el taller de día (esmalte) y la noche (grafito). El pozo de instrumentos es siempre oscuro, como una ventana de display.

### Primary
- **Señal naranja** (`signal-light` / `signal-dark`): banda de emisión, pestaña activa, cable de señal, foco, tecla de encendido cuando el servidor está en espera. También es el color de las acciones primarias en tema oscuro.
- **Primer oscuro** (`primer-light`): relleno de las acciones primarias en tema claro, donde el naranja brillante no daría contraste suficiente con texto claro.
- **Tinta sobre señal** (`signal-ink-light` / `signal-ink-dark`): todo el texto que se apoya sobre naranja o sobre la tecla oscura del estado encendido.

### Secondary
- **Verde enlace** (`link-light` / `link-dark`): confirmación de enlace activo, miniaturas listas, estados «Lista» y «Al día». Nunca se usa como adorno.
- **Ámbar de aviso** (`warning-light` / `warning-dark`): escaneos en curso y avisos que no bloquean.
- **Rojo de baja** (`danger-light` / `danger-dark`): errores, acción destructiva y texto de validación.

### Neutral
- **Esmalte** (`enamel-light`): superficie de paneles y módulos en tema claro.
- **Lienzo** (`canvas-light`): fondo de página en tema claro; también fondo de campos y pozos de luz.
- **Tinta** (`ink-light`) y **Grafito** (`graphite-dark`): texto principal en claro y superficie de paneles en oscuro.
- **Habitación** (`room-dark`): fondo de página en tema oscuro.
- **Pozos** (`well`, `well-raised`, `well-line`): la ventana de instruments; no cambia con el tema. `well-text` y `well-muted` son su texto.

### Named Rules
**The Orange Is State Rule.** El naranja solo aparece cuando hay emisión, una acción primaria, una pestaña activa, un enlace o una selección. Si se usa para decorar, deja de significar «esto está vivo». La única excepción es el campo del icono de app y del favicon, donde el naranja es la marca.

**The Dark Well Rule.** La ruta de señal, las lecturas, el preview del nombre y cualquier dato de instrumento viven en un pozo oscuro en los dos temas. La luz del entorno cambia el chasis, no el display.

**The Short Signal Rule.** Verde para enlace y listo; ámbar para aviso; rojo para error. No hay un cuarto acento y ninguno de los tres se usa como fondo de página.

## Typography

**Display Font:** Chivo Variable (con Segoe UI de respaldo)
**Body Font:** Chivo Variable (con Segoe UI de respaldo)
**Label/Mono Font:** Chivo Mono (con Cascadia Mono / Consolas de respaldo)

**Character:** Chivo es una grotesca de señalización, con mayúsculas anchas y una curvatura recognoscible; se comporta igual de bien en un titular de cartel que en una etiqueta de 11 px. Chivo Mono es el instrumento: números tabulares, rutas, horas, direcciones y atajos. No se usa como disfraz técnico para párrafos.

### Hierarchy
- **Display** (800, 78 px en escritorio; 70/58/38/32 px según ancho, 0.88): titular de estado de Inicio y títulos de página. Mayúsculas y tracking negativo contenido (-0.025em). Es la voz más grande de la app y no lleva etiqueta encima.
- **Title** (700, 24–32 px, 1.1): título de la reproducción en curso y del bloque de actualizaciones.
- **Body** (400, 13.5–14.5 px, 1.55): descripciones de página, notas y mensajes de estado; medida máxima de 66ch en las descripciones.
- **Body small** (400, 12 px, 1.5): notas de campos, resúmenes de carpeta, rutas de «Seguir viendo» y mensajes del registro. Nunca por debajo de 12 px.
- **Label** (700, 11–12 px, mayúsculas): títulos de raíl, microetiquetas de puerto, botones, pestañas y chips. Tracking 0.05–0.11em; nunca en párrafos largos.
- **Data** (Chivo Mono, 400–600, 11–12 px; cifras de 34 px): horas, direcciones, rutas, contadores, etiquetas de estado y posiciones de reproducción; `tabular-nums` siempre que el valor cambie.

### Named Rules
**The One Voice Rule.** Chivo lleva titulares, cuerpo, controles y etiquetas. Chivo Mono solo lleva lo que es dato, ruta, hora, atajo o medida.

**The Poster State Rule.** El estado del servidor es el titular más grande de la aplicación. No se le pone kicker, número de sección ni etiqueta pequeña encima; el color y la escala ya lo anuncian.

**The Readable Floor Rule.** Ningún texto funcional baja de 11 px; el cuerpo y las notas no bajan de 12 px. Las mayúsculas se reservan para etiquetas y titulares cortos; los párrafos nunca van en mayúsculas.

## Layout

Contenedor máximo de **1320 px** con 28 px de margen lateral desde `sm` (16 px en móvil). La cabecera comparte ese ancho: una fila con marca, canales y utilidades desde 1280 px, y dos filas por debajo; es sticky solo a partir de 1280 px. En móvil la fila de canales es un carril horizontal con desplazamiento táctil, sin barra visible; las pestañas miden 44 px de alto, la activa se lleva a la vista y un degradado funcional en el borde derecho avisa de que hay más canales. Los iconos de canal se omiten en ese carril para ganar espacio.

Inicio rompe el contenedor con dos bandas a sangre: la **banda de emisión** y la **bahía**. La banda tiene titular a la izquierda y la llave de servidor a la derecha (se apila por debajo de 1024 px). La bahía lleva una fila de herramientas, el recorrido de señal en una fila solo desde 1160 px (columna por debajo) y una regleta de cuatro lecturas. Debajo, una retícula de 12 columnas reparte «Ahora en pantalla» (5) y «Últimos movimientos» (7); el pliegue de 900 px alcanza su arranque y los paneles completos quedan a un desplazamiento corto.

Las demás secciones viven dentro del contenedor. Carpetas usa una retícula 8/4: fuentes compartidas y publicación a la izquierda, qué se comparte a la derecha; en móvil el orden es fuentes, qué se comparte, publicación. Reproductores abre con un panel ancho de reproducción y sigue con equipos vistos / seguir viendo a mitades. Actividad reserva una altura mínima de panel para que el filtro no haga saltar la página. Opciones usa 7/5: identidad y Windows a la izquierda, actualizaciones y acerca del prototipo a la derecha.

Ritmo vertical: 28 px entre cabecera de página y contenido, 20 px entre módulos, 48 px de padding inferior. Los controles miden 36 px de alto (40 px en móvil para acciones de bahía y 44 px para las pestañas compactas) y las filas de registro 44–56 px. Puntos de ruptura usados: 360, 640, 768, 1024, 1160 y 1280 px.

**The Full-Bleed Means Machine Rule.** Las únicas superficies a sangre son la banda de emisión y la bahía de Inicio. Todo lo demás vive en el contenedor: si otra página empieza a llenar el ancho con bandas de color, deja de ser un módulo.

## Elevation & Depth

El sistema es **plano por capas tonales**. Los paneles son una superficie esmalte o grafito con un borde de 1 px; no llevan sombra ancha ni halo. La profundidad aparece en tres sitios concretos: los **pozos** de instrumento (fondo casi negro y sombra interior), las **teclas** (una línea clara superior y una línea oscura inferior que sugieren pulsación) y las **capas flotantes** (diálogos, paleta, tooltips y avisos), que sí usan sombra de elevación con desplazamiento y desenfoque.

El haz de Magic UI solo rodea el nodo del servidor en la bahía cuando está emitiendo; es un trazador de señal, no un adorno para tarjetas. Los pulsos de los cables y el latido de los LED también son estado: desaparecen cuando el servidor está en espera.

### Shadow Vocabulary
- **Pozo** (`inset 0 2px 5px rgb(0 0 0 / 0.5)`): pista del interruptor y ventanas de instrumento.
- **Tecla** (`inset 0 1px 0 rgb(255 255 255 / 0.18)`): botones primarios, llave de emisión y tecla de encendido.
- **Diálogo** (`0 28px 70px rgb(0 0 0 / 0.48)`): solo capas modales y la paleta.
- **Aviso** (`0 18px 42px rgb(0 0 0 / 0.32)`): toasts de Sonner.
- **Tooltip** (`0 10px 26px rgb(0 0 0 / 0.28)`): ayuda contextual.

**The No Decorative Glow Rule.** Las sombras de color, los halos y las sombras duras sin desenfoque no existen en este acabado. La luz que comunica estado es el naranja de la banda y los pulsos de la señal, no un resplandor.

## Shapes

El vocabulario formal es de **hardware de precisión**: radios cortos, aristas rectas, conectores cuadrados y surcos. La escala es 3 px para chips, 4 px para controles, 6 px para puertos y pozos de nodo, 10 px para paneles y 12 px para diálogos. No hay píldoras ni tarjetas de radio grande; las únicas formas redondas son los LED de estado, los terminales del símbolo y los conectores del cable.

Los bordes son de 1 px y su color es siempre un token de línea (nunca un borde de acento grueso en una esquina redondeada). Los interruptores son balancines rectangulares; los campos, rectángulos con foco naranja; los botones, teclas de 4 px con una línea interior. Los cables de señal son líneas de 2 px con nodos; el progreso es una regla con marcas, no una barra de píldora. El símbolo de marca retoma ese mismo vocabulario: una V de cable de parcheo, dos terminales y dos arcos de señal.

## Components

### Marca · «Emisora»
El símbolo es una V de 64 unidades dibujada como cable de parcheo: trazo de 7.2 px con extremos redondos, terminales de 4.6 px de radio en los vértices superiores y dos arcos de emisión de 4.4 px de trazo (radios 12 y 19) centrados en el terminal derecho. Es **monocromo**: hereda el color del contexto (crema sobre grafito, tinta sobre esmalte, tinta sobre naranja) y no lleva caja en la cabecera ni en el nodo del servidor. La palabra es «VibeDLNA» en Chivo 800, caja baja, tracking -0.022em; en cabecera mide 19 px junto al símbolo de 36 px y la insignia de versión. El **icono de app/favicon** es la excepción de color: caja naranja de señal con el símbolo en tinta (variante oscura en tinta con símbolo naranja). Área de respeto: el alto de un terminal; mínimos: símbolo 20 px, bloque horizontal 150 px, icono 16 px. Los archivos fuente, PNG, ICO y reglas están en `brand/`; la implementación web es `BrandMark` en `web-prototype/src/components/brand.tsx`. La app WinForms usa el icono de app en ejecutable, ventana y bandeja, y dibuja el símbolo suelto en tinta sobre su barra de título; su paleta y resto de UI no adoptan estos tokens. No se usa el logo anterior de cámara.

### Cabecera y navegación
Marca con el símbolo Emisora de 36 px, la palabra «VibeDLNA» de 19 px en Chivo 800 y la versión; el nombre del dispositivo va debajo en mono de 11 px. El símbolo hereda el color del texto (crema en oscuro, tinta en claro) y no lleva caja. Los canales son pestañas de 36 px en escritorio (44 px en el carril compacto) con icono de 14 px (solo escritorio), etiqueta en mayúsculas de 11 px y contador mono cuando existe. La pestaña activa es un bloque naranja con tinta oscura; las inactivas son texto apagado con hover de superficie. Debajo de 1280 px la navegación pasa a una segunda fila; en móvil se convierte en carril horizontal sin iconos, con la pestaña activa desplazada a la vista y un degradado funcional como pista de que hay más. `Alt+1…5` cambia de canal y está anunciado en `aria-keyshortcuts`.

### Botones
Teclas rectangulares de 4 px, 32–44 px de alto, mayúsculas de 11–12.5 px y tracking 0.05em. **Primario**: naranja primer en claro y naranja señal en oscuro, con tinta adecuada. **Secundario**: superficie del panel y borde de línea. **Fantasma**: solo texto y hover. **Peligro**: rojo de baja. **Pozo**: superficie `well-raised` y texto claro para acciones dentro de la bahía; nunca cambia con el tema. Todos traducen 1 px al pulsarse y devuelven foco visible de 2 px con offset.

### Paneles y raíles
Un panel es una sección de 10 px de radio con borde de 1 px y superficie de tarjeta. El raíl superior de 52 px lleva título en mayúsculas de 11 px, metadatos de 12 px y una acción opcional a la derecha. El contenido se separa con divisores de 1 px o con Pozos; no se anidan tarjetas ni sombras dentro de un panel. Las filas pueden tener hover de superficie, pero el panel no cambia de elevación.

### Bahía y ruta de señal (signature)
El componente que define el sistema. En la banda de emisión: titular de 32–78 px y llave de 160–176 px que alterna entre tinta sobre naranja (encendido) y naranja sobre grafito (en espera). En la bahía: fila de herramientas con estado de enlace, dirección, copiar y reescanear; debajo, el recorrido **Entrada · este PC → Servidor VibeDLNA → Salida · reproductor**. Los nodos de entrada y salida comparten ficha de puerto (icono de 40 px, microetiqueta de 11 px, nombre de 14 px, dato mono de 12 px). El nodo central es una tecla de 6 px de radio con haz de señal cuando está activo. Los cables son líneas de 2 px; encendidos llevan un pulso claro en movimiento, apagados son discontinuos. La regleta inferior tiene cuatro lecturas de 34 px en Chivo Mono con NumberFlow; al apagar se convierten en guiones.

### Interruptores
Balancín rectangular de 50 × 28 px sobre pista oscura con sombra interior; el pulgar es un rectángulo de 20 px. Apagado: pista de pozo y pulgar claro. Encendido: pista naranja y pulgar de tinta. El área táctil se amplía 8 px por lado y la etiqueta asociada también lo activa. No hay interruptores en forma de cápsula.

### Campos y formularios
Campos de 40–44 px, radio 4 px, fondo de lienzo y borde de 1 px; el foco añade contorno naranja de 2 px. Los campos de ruta usan Chivo Mono. El error se escribe debajo, en rojo de baja, con `aria-invalid` y `role="alert"`. La ayuda nunca desaparece en favor del error sin dejar el campo descrito. Los diálogos de alta y baja usan cabecera con título de 24 px, cuerpo y pie con borde; el de baja usa el rojo solo en el icono y la acción destructiva.

### Paleta de comandos, diálogos y avisos
La paleta de Radix + cmdk es un panel de 10 px con campo de búsqueda de 56 px, grupos con título en mayúsculas de 11 px, resultado seleccionado en bloque naranja con tinta oscura y pie con atajos. Los diálogos y alertas usan velo oscuro sin desenfoque decorativo y sombra de elevación. Los avisos de Sonner son tiras rectangulares de 8 px de radio con icono semántico, título de 13 px, descripción de 12 px y acción en tecla primaria; pueden apilarse, pausarse y ofrecer «Deshacer».

## Do's and Don'ts

### Do:
- **Do** reservar el naranja para emisión, acciones, selección, enlaces y foco; si no comunica estado, sobra.
- **Do** usar la marca «Emisora»: símbolo monocromo sin caja en la interfaz (36 px en cabecera) y palabra «VibeDLNA» en Chivo 800; la caja naranja se reserva para el icono de app y el favicon.
- **Do** mantener los pozos oscuros en ambos temas y llevar allí ruta, lecturas, preview y datos técnicos.
- **Do** usar Chivo para la voz y Chivo Mono solo para datos, rutas, horas, atajos y medidas.
- **Do** hacer que el apagado se note en tres sitios: la banda cambia, el cable se corta y las lecturas pasan a guiones.
- **Do** mantener el foco visible de 2 px con offset y las áreas táctiles de interruptores ampliadas.
- **Do** respetar `prefers-reduced-motion`: los pulsos, el haz, los destellos y las transiciones se desactivan o acortan.
- **Do** conservar los radios en la escala 3/4/6/10/12 px y los bordes en 1 px.

### Don't:
- **Don't** volver al panel con barra lateral, tarjetas redondeadas y chips de color por todas partes; ese mundo es el anterior y el usuario lo descartó.
- **Don't** anidar tarjetas dentro de paneles: para agrupar, usa raíles, divisores y pozos.
- **Don't** usar degradados decorativos, texto con degradado, vidrio esmerilado ni halos de color.
- **Don't** usar naranja como color de fondo de páginas completas ni como adorno de tarjetas; la banda de emisión es la única superficie naranja grande.
- **Don't** poner kickers ni etiquetas pequeñas encima de un titular; el titular ya carga con la jerarquía.
- **Don't** animar `width` ni `height`: el progreso y las barras usan `transform: scaleX()`; las transiciones de layout son de Sonner y no se imitan en componentes propios.
- **Don't** bajar de 11 px en texto funcional ni de 12 px en cuerpo; no escribir párrafos en mayúsculas.
- **Don't** presentar los datos de ejemplo como actividad real ni conectar el prototipo a la app WinForms sin una fase de backend.
- **Don't** reutilizar el logo anterior de cámara ni añadir contorno, sombra, degradado, rotación o estiramiento al símbolo; no reescribas la palabra en mayúsculas sostenidas.

## Implementación nativa Rust + Slint (fases 1–5)

La app nativa en `rust/vibedlna-app` adapta esta misma dirección a una ventana de escritorio
con Slint; no es una copia del DOM ni una segunda identidad visual.

- **Tema y tokens:** viven en `export global Theme` dentro de `rust/vibedlna-app/ui/app.slint`.
  `bg`, `surface`, `ink`, `muted`, `faint`, `line`, `line-strong`, `signal`, `signal-ink`,
  `danger`, `focus`, `focus-action` y `good` cambian con `Theme.dark` (salvo `focus-action`, que
  es crema en ambos temas para el botón oscuro). La bahía (`bay`, `bay-line`, `bay-ink`,
  `bay-muted`) y el botón de acción sobre naranja (`action`, `action-hover`, `action-pressed`,
  `action-ink`) son oscuros en ambos temas. La banda naranja es `Theme.signal`. El foco visible
  es un borde interior de **2 px**: `Theme.focus-action` en el botón principal y `Theme.focus`
  en los secundarios. `line-strong` se ajustó para que los bordes de control superen 3:1.
  `faint` en claro es `#596157` (≥4,5:1 también sobre el lienzo). Todo texto sobre naranja va en
  tinta al 100 %, sin opacidad, y el estado del paso en curso (`EN CURSO`) usa `Theme.danger` en lugar de naranja sobre
  superficie.
- **Tipografía:** Chivo variable (400/600/700/800) y Chivo Mono, embebidas con sus licencias OFL
  en `rust/vibedlna-app/fonts/`. Los rótulos de instrumento y metadatos funcionales son mono en
  mayúsculas de **11 px**; el cuerpo de los paneles es 11–13 px y los títulos 14–46 px. Solo la
  insignia de versión (decorativa) queda a 10 px. En esta ventana compacta de 1180 × 690 los
  microtextos de 9–10 px del rediseño web se subieron a 10–11 px.
- **Cabecera y barra de título integrada (64 px):** la ventana no tiene marco nativo (`no-frame`):
  la cabecera es la barra de título y se arrastra con `WindowMoveArea`. Símbolo Emisora de 32 px
  en `Theme.ink`, palabra «VibeDLNA» en Chivo 800 de 23 px, insignia de versión, divisor,
  subtítulo «EMISORA · BIBLIOTECA LOCAL» y nombre del dispositivo; a la derecha, chip dinámico
  del servidor (`SERVIDOR EN LÍNEA` con LED verde, `SERVIDOR DETENIDO` o `SIN SERVIDOR` con LED
  naranja), botón `CAMBIAR TEMA`, divisor y tres `WindowButton` de 40 × 32 px: minimizar,
  maximizar/restaurar (icono según `Window.maximized`) y cerrar. Los controles tienen anillo de
  foco, activación con Espacio/Intro y etiquetas accesibles; el cierre aplica la misma lógica de
  bandeja que el cierre nativo. El título de la ventana (barra de tareas/Alt+Tab) es «VibeDLNA».
  El borde de redimensionado es de 6 px salvo maximizada. El doble clic en la cabecera no maximiza.
- **Barra de navegación (42 px):** bajo la cabecera, tres pestañas `INICIO`, `REPRODUCTORES` y
  `ACTIVIDAD` en Chivo Mono 11 px/600 con mayúsculas; la activa va en `Theme.ink` con un
  subrayado naranja de 2 px y las inactivas en `Theme.muted`. Fondo `Theme.bg`, línea inferior
  de 1 px. `NavTab` es enfocable (anillo interior de 2 px) y activa con ratón, Espacio o Intro.
  El pie y la cabecera son comunes a las tres secciones.
- **Banda de emisión de Inicio (144 px):** `Theme.signal`, titular dinámico de 46 px en Chivo 800, detalle
  en 13 px y columna de acciones a la derecha: botón principal oscuro de 210 × 40 px
  (`INICIAR SERVIDOR` / `DETENER SERVIDOR`), botón secundario fantasma de 210 × 32 px
  (`REESCANEAR` / `LEYENDO…`) y una pista de 11 px en mono con la dirección
  `http://<ip>:<puerto>` o la acción sugerida (`PULSA INICIAR PARA COMPARTIR`,
  `AÑADE CARPETAS PRIMERO`). Con el servidor activo, la portada dice «BIBLIOTECA AL AIRE» y el
  detalle nombra la dirección real; con el servidor detenido y carpetas disponibles, dice
  «BIBLIOTECA LISTA» y aclara que el servidor está detenido. El texto de estado sale del
  escaneo y del servidor reales; nunca se simula un servidor. El botón principal está
  deshabilitado cuando no hay carpetas y el servidor no está activo.
- **Bahía de instrumentos de Inicio (82 px):** siempre oscura. Bloque de contexto a la izquierda y cuatro
  lecturas (`CARPETAS`, `VIDEOS`, `AUDIOS`, `IMÁGENES`) separadas por divisores de 1 px; cifras
  en Chivo 800 de 38 px. El bloque de contexto nombra el estado del servidor: «Servidor DLNA
  activo; esperando reproductor.», «Servidor DLNA detenido; puedes iniciarlo cuando quieras.» o
  «Sin carpetas disponibles; no hay nada que emitir.».
- **Cuerpo de Inicio:** dos módulos de rack de 8 px de radio con borde de 1 px: a la izquierda
  «CARPETAS DE LA BIBLIOTECA» (filas de 40 px con LED, nombre, ruta, resumen de conteos/tamaño y
  estado `LISTA`/`PARCIAL`/`SIN ACCESO`, más estado vacío con indicación de `--media`), y a la
  derecha «MARCHA DE LA MIGRACIÓN», subtítulo «Fase 2 · servidor DLNA en curso», cinco pasos
  numerados (`LISTO`/`EN CURSO`) y la nota «WinForms sigue operativa hasta la paridad.».
  El paso 3, «Servidor DLNA/UPnP», describe su alcance en dos líneas («SSDP, medios,
  miniaturas, metadatos y actividad») para no truncar el detalle en el ancho de 384 px; el
  resto de pasos mantiene una línea.
- **Reproductores:** título de página `REPRODUCTORES` en Chivo 800 de 34 px y subtítulo de 13 px
  («Equipos que pidieron algo a este servidor. Se reconocen por su identidad, no por el
  nombre.»); a la derecha, estado en mono 11 px: `EN VIVO · SE ACTUALIZA CADA 2 S` en verde o
  `SERVIDOR DETENIDO · ÚLTIMOS DATOS GUARDADOS` en tenue. Dos módulos de rack a partes iguales:
  **VISTOS EN LA RED** (contador `N EN 30 DÍAS`; filas de 54 px con LED verde si está viendo,
  nombre del reproductor, meta `dispositivo · uuid corto` o IP, y a la derecha la píldora
  «Viendo» con punto verde o el tiempo `hace …`) y **SEGUIR VIENDO** (nota «lo guarda cada
  reproductor», contador `N EN 7 DÍAS`; filas de 58 px con título, carpeta · reproductor,
  porcentaje entero y barra de 128×4 px con relleno `Theme.signal` sobre `Theme.line`). Estados
  vacíos centrados: «Ningún reproductor ha pedido nada todavía.» y «Nadie ha dejado nada a
  medio ver.».
- **Actividad:** título `ACTIVIDAD` de 34 px y subtítulo con la ruta del registro
  (`%APPDATA%\VibeDLNA-rs\VibeDLNA.log` o la real con `--data-dir`); barra de filtros con cinco
  píldoras (`Todo`, `Reproducción`, `Navegación`, `Servidor`, `Errores`) — activa en tinta con
  texto `Theme.surface`, inactiva en `Theme.surface` con borde — y campo de búsqueda de
  250×32 px a la derecha con placeholder «Buscar en el registro». Debajo, un módulo con
  cabecera `REGISTRO DE LA SESIÓN` y contador (`N MOVIMIENTOS` / `N DE M` / `SIN
  MOVIMIENTOS`); filas de hora (`HH:MM:SS`, mono 11 px), tipo (Chivo 11 px/700: Reproduce en
  `Theme.good`, Navega en tinta, Servidor en `Theme.muted`, Error en `Theme.danger`) y mensaje
  en Chivo Mono 12 px con ajuste de línea. Estados vacíos: «Todavía no hay movimientos en esta
  sesión.» o «Nada coincide con el filtro.». El mensaje no está en una tarjeta anidada: vive
  dentro del módulo con separadores de 1 px.
- **Carpetas:** título `CARPETAS` de 34 px y subtítulo «Cada carpeta aparece como una entrada
  en la TV. Quitar una no cambia las demás ni su avance.», con `AÑADIR CARPETA` a la derecha.
  Dos módulos de 386 y 495 px: **COMPARTIDAS** (contador `N EN LA TV`, filas de 64 px con LED,
  nombre, ruta y conteos/tamaño del último escaneo, chip de estado y botón `QUITAR` con
  variante `danger`; lista con `Flickable` y `ScrollThumb`) y **QUÉ SE COMPARTE** (cuatro
  filas con `ToggleSwitch`: Vídeo, Música, Imágenes y «Detectar cambios solo», con sus
  formatos admitidos o la promesa de que un archivo nuevo aparece sin reescanear). Una nota
  al pie de la lista indica el resultado de la última acción (por ejemplo «Carpeta quitada.»
  o «Deja al menos un tipo de archivo activo.») o el override de `--media`. Los estados de
  fila usan `LISTA` en `Theme.good`, `PARCIAL`/`SIN ESCANEAR` en `Theme.muted` y
  `SIN ACCESO`/`NO DISPONIBLE` en `Theme.danger`.
- **Opciones:** título `OPCIONES` y subtítulo «Se guardan solas al cambiarlas.». A la
  izquierda, módulo **SERVIDOR** con «Nombre en la TV» (campo de 488×34 px y `APLICAR`),
  «Dirección» (puerto fijo 8210 · red local, con la URL real o el texto de espera), el
  interruptor «Compartir al abrir la app» y la nota de guardado. A la derecha, columna con dos
  tarjetas: **WINDOWS** (218 px, tres `ToggleRow` separados por líneas de 1 px: «Abrir con
  Windows» / «Abre minimizada en la bandeja», «Cerrar la ventana la deja en la bandeja», y
  «Evitar que el PC se suspenda mientras alguien ve algo» / «Solo mientras hay alguien en
  «Viendo ahora»; el resto del tiempo manda tu plan de energía.») y **ACERCA DE** (rellena el
  resto) con Aplicación, Versión, Datos (ruta real o simbólica) y la nota «Bandeja, inicio,
  energía, actualizador e instalador ya funcionan. Release v0.1.1 publicada; quedan PC limpio y
  firma. WinForms sigue operativa.». La columna izquierda añade bajo SERVIDOR la sección
  **ACTUALIZACIONES**: cabecera de 40 px, fila con «VibeDLNA 0.1.1» (Chivo 13 px, 600), estado
  en 11 px con ajuste de línea («Sin revisar todavía.», «Comprobando actualizaciones en
  GitHub…» o «Revisado hoy a las HH:mm · …») y `ActionButton` de 116×32 px con «Buscar ahora» o «Actualizar» (variante
  primaria solo cuando hay actualización; deshabilitado y al 55 % mientras trabaja). Los
  interruptores (`ToggleSwitch` dentro de `ToggleRow`) usan pista
  `Theme.signal` con knob `Theme.signal-ink` encendidos y `Theme.line` con knob `Theme.muted`
  apagados, foco visible y Espacio/Intro.
- **Bandeja y tareas de Windows (ronda 10):** la app muestra el icono Emisora en el área de
  notificación mediante `SystemTrayIcon` de Slint, con tooltip «VibeDLNA · compartiendo» o
  «VibeDLNA · detenido» y menú nativo Mostrar / Iniciar-Detener servidor / Salir; el clic
  izquierdo muestra la ventana. Cerrar la ventana con el ajuste activo la oculta sin detener el
  servidor; con el ajuste apagado, cierra de verdad. `--minimized` permite arrancar sin mostrar
  la ventana. El inicio con Windows usa el valor propio `VibeDLNA-rs` en
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (no toca el `VibeDLNA` de WinForms).
- **Actualizador y portapapeles (ronda 11):** Opciones gana la sección ACTUALIZACIONES con
  versión, estado y botón `Buscar ahora`/`Actualizar`; la primera entrada en Opciones comprueba
  en segundo plano (en QA solo con `VIBEDLNA_RS_QA_UPDATE_AUTOCHECK=1`). La paleta suma
  «Copiar dirección» (grupo Servidor) y «Buscar actualizaciones» (grupo Sistema) y pasa a 11
  comandos. «Copiar dirección» escribe la URL real de `description.xml` en el portapapeles y
  deja constancia en el registro (y en la nota de Opciones si está visible); no hay toast
  global. Los estados de actualización usan texto funcional en Chivo 11 px, sin animaciones ni
  colores nuevos; solo el botón «Actualizar» adopta la variante primaria naranja.
- **Paleta de comandos:** en el extremo derecho de la barra de navegación hay un disparador de
  252×28 px con lupa, «Buscar o ejecutar» y una tecla dibujada `Ctrl K`; Ctrl+K abre la paleta
  desde cualquier foco. La paleta sustituye la ventana por un fondo `Theme.bg` con una tarjeta
  de 640 px, radio 12 px, borde `Theme.line` y fondo `Theme.surface`, centrada a partir de
  calculada con su contenido (`y = (alto de ventana − alto de tarjeta)/2 − 16 px`), de modo que
  las 11 filas quedan centradas y caben a 690 px. Arriba, buscador de 54 px con lupa de 16 px y subrayado de 2 px en
  `Theme.signal` cuando tiene foco; el texto de ejemplo es «Buscar una sección o acción…».
  Debajo, filas de 40 px con título Chivo 14 px (700 si está seleccionada) y grupo en Chivo
  Mono 10 px a la derecha (`IR`, `SERVIDOR`, `SISTEMA`); la seleccionada lleva fondo `Theme.bg`,
  radio 7 px y barra naranja de 3×20 px, y el hover comparte el fondo. Sin resultados, un
  bloque de 126 px muestra «Sin resultados para «…»» y «Prueba con «carpetas», «servidor» o
  «tema».». El pie de 34 px lleva «FLECHAS ELEGIR · ENTER EJECUTAR · ESC CERRAR» y el contador
  `N COMANDOS` / `N DE M COMANDOS` / `SIN COMANDOS`. Un `TouchArea` de fondo cierra al pulsar
  fuera; la tarjeta absorbe los clics. Las filas y el buscador declaran roles accesibles y la
  paleta actualiza un resumen para lectores de pantalla.
- **Listas y desplazamiento:** sin `std-widgets`; cada lista usa `Flickable` (rueda/arrastre) y
  `ScrollThumb`, una barra propia de 3 px en `Theme.line-strong` que solo aparece si el
  contenido no cabe. En la ronda 14 el pulgar es arrastrable: el componente tiene un área
  sensible de 12 px (el pulgar de 3 px queda en el mismo sitio visual), `content-y` enlaza
  bidireccionalmente con el `Flickable` y el arrastre o la rueda sobre la barra actualizan el
  desplazamiento; el pulgar pasa a `Theme.ink` con hover o pulsado. Las filas tienen altura
  fija o calculada para que el desplazamiento sea estable.
- **Foco y tabulación (ronda 15):** Tab y Mayús+Tab siguen el orden del árbol de Slint
  (cabecera/tema → navegación → paleta → controles de la página) y envuelven en los extremos;
  Espacio/Intro activan botones e interruptores. El anillo de foco `Theme.focus` de 2 px se
  capturó en «CAMBIAR TEMA» y en un interruptor de Opciones; dentro de la paleta Tab sigue
  atrapado. No hay cambios de tokens ni de aspecto en reposo.
- **Tema del sistema en vivo (ronda 14):** si el ajuste guardado es `System`, un temporizador
  de 2 s lee `AppsUseLightTheme` y, si cambia, actualiza `Theme.dark` y registra «Tema del
  sistema: claro/oscuro.». El botón «Cambiar tema» fija un tema explícito y deja de seguir al
  sistema; no hay selector `System` en la UI. No cambia tokens ni añade animaciones.
- **Pie (32 px):** origen de los datos y configuración a la izquierda; en el otro extremo,
  «DLNA/UPnP · UUID Y PUERTO 8210 SE CONSERVAN». Es una promesa de contrato; el estado real
  del servidor se ve en el chip, la portada y la bahía.
- **Componentes:** `ActionButton` (ratón, foco visible y Espacio/Intro; variante
  `signal-ghost` para el botón secundario sobre naranja y `danger` para quitar), `NavTab`,
  `FilterChip`, `ToggleSwitch`, `ToggleRow`, `ScrollThumb`, `BayReadout`, `FolderRowView`,
  `FolderPageRow`, `StepRow`, `EmptyLibrary`, `PlayersPanel`, `ResumePanel`,
  `CommandTrigger`, `PaletteRowView`, `CommandPaletteOverlay`, `VibeTray` (SystemTrayIcon),
  `CarpetasPage`,
  `OpcionesPage`, `ReproductoresPage` y `ActividadPage`. Un `FocusScope` raíz intercepta
  Ctrl+K y Escape; la barra de navegación y la fila de filtros de Actividad capturan
  Izquierda/Derecha/Inicio/Fin. Todo el texto que no
  es marca sale de `AppData`, que se alimenta del escaneo real, del estado del servidor, de
  `activity_snapshot()`/JSON guardados, de la sesión de actividad y de `view_model.rs`
  (formatos, filas, ajustes normalizados y `ServerFeedback`).
- **Marca en Windows:** `assets/app.ico` y el recurso generado por `build.rs` desde
  `CARGO_PKG_VERSION` incrustan el icono, la versión y la descripción «VibeDLNA nativo (Rust +
  Slint)» en el ejecutable; la ventana usa `assets/app-icon.svg` como icono de barra de título
  y tareas. El instalador Inno Setup usa `assets/app.ico` como icono y muestra la licencia
  (`LicenseFile`). El panel de marcha de Inicio dice «Fase 5 · release 0.1.1 publicada» y el
  paso 5 «Quedan PC limpio y firma». La app usa el renderer software de Slint por defecto, sin
  OpenGL ni el OSD «NORMAL» del entorno; `SLINT_BACKEND` permite forzar otro backend. La ventana
  integra su barra de título en la cabecera y no muestra barra nativa.
- **Límites de esta implementación:** la ventana tiene navegación y pantallas reales de Inicio,
  Carpetas, Reproductores, Actividad y Opciones; el servidor genera miniaturas, mide
  metadatos, registra actividad y hace auto-rescan robusto; la app espera carpetas, escribe
  `VibeDLNA.log` (rotación 1 MiB) y persiste los ajustes con reversión si falla el guardado.
  La paleta ofrece los 11 comandos de WinForms, incluidos «Copiar dirección» y «Buscar
  actualizaciones». La **release v0.1.1 está publicada** como app aparte, bajo GPL-3.0-only y
  sin firmar, con ZIP portable, instalador Inno Setup, `LICENSE` y workflow de CI de Rust; se
  probaron instalación/desinstalación silenciosa, ejecución portable, autoactualización con el
  ZIP real, la actualización real 0.1.0 → 0.1.1 y reinstalación con la app en marcha. Faltan la ruta de señal PC → VibeDLNA → TV,
  Windows 10/PC limpio y un certificado de firma real. El empaquetado admite firma Authenticode
  opcional (probada con autofirmado temporal); los artefactos finales no están firmados.
  Faltan el recuento de miniaturas y los metadatos en la UI, el selector `System` en la
  interfaz y las pruebas de arrastre táctil de la barra. Las tareas de Windows (instancia única, bandeja,
  cierre a bandeja, `--minimized`, inicio con Windows y mantener despierto) y el actualizador
  de GitHub están implementados; las acciones del menú de bandeja, el aviso modal de instancia
  duplicada y la copia real al portapapeles no se probaron interactivamente, y el inicio con
  Windows se probó con una clave de registro redirigida. La actualización se probó con un
  mock local (incluido redirect), con el ZIP empaquetado real y con la actualización real
  0.1.0 → 0.1.1 desde GitHub en una copia aislada; falta probar una actualización desde una
  release posterior a la 0.1.1. Las flechas en
  pestañas y píldoras y los atajos de la paleta (Ctrl+K, flechas, PageUp/PageDown, Intro,
  Escape) están implementados y se validaron con mensajes Win32, no con teclado físico; Tab y
  Mayús+Tab se validaron en la ronda 15 con mensajes Win32 (tema, interruptores de Opciones,
  botón Buscar ahora y vuelta atrás; Espacio/Intro); falta teclado físico y lector de pantalla;
  el puntero no mueve la selección de la
  paleta (solo el clic); la paleta calcula su alto con el contenido (11 filas caben a 690 px)
  y no tiene desplazamiento interno. La búsqueda se probó en lógica y tecleo en la paleta; el
  buscador de Actividad no se tecleó. El diálogo nativo de carpeta y el tecleo del nombre en
  Opciones no se automatizaron; `IFileOpenDialog` bloquea el hilo de UI mientras está
  abierto. Las capturas de referencia están en `rust/screenshots/` (14 imágenes; Inicio,
  Carpetas, Reproductores, Actividad, Opciones y paleta en ambos temas, Inicio vacío y barra de
  título integrada en un recorte de 1180 × 64). En la ronda 18 se regeneraron las 13 capturas
  de la app y el recorte para reflejar la versión 0.1.1, la barra de título integrada y los
  textos de release; los fixtures de QA usaron el puerto 18210 para no chocar con la app
  instalada en 8210. En la ronda 11 se regeneraron Inicio, Opciones y paleta; en la ronda 12,
  Inicio y Opciones; en la ronda 17, Inicio y Opciones. En la ronda 14 no cambiaron las
  capturas: el pulgar en reposo conserva tamaño y posición; el arrastre y el tema en vivo se
  verificaron con capturas de QA fuera del repositorio. El detalle técnico está en
  `MIGRACION_RUST.md` y `rust/README.md`.
