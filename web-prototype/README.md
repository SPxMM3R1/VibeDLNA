# VibeDLNA · Rediseño web «Bahía de señal»

Capa web (React + TypeScript + Vite) del prototipo de VibeDLNA, rediseñada con una identidad propia: **no sigue la interfaz WinForms actual, ni el prototipo anterior de barra lateral y tarjetas, ni la estética que dicta el video de referencia**. Las librerías reales del video siguen siendo la base técnica, pero el mundo visual es nuevo.

Es un prototipo funcional con datos de ejemplo: **todavía no está conectado al servidor WinForms ni sustituye a la app de escritorio**.

El sistema visual está documentado en [DESIGN.md](../DESIGN.md), los hechos de producto en [PRODUCT.md](../PRODUCT.md) y el contrato de esta superficie en [.impeccable/surfaces/web-prototype.md](../.impeccable/surfaces/web-prototype.md).

## La dirección: «Bahía de señal»

VibeDLNA se presenta como la bahía de parcheo de la casa. En **Inicio**, una banda naranja ocupa todo el ancho y dice si el PC está emitiendo; a la derecha está la llave grande del servidor. Debajo, una bahía oscura muestra el recorrido real **PC → VibeDLNA → TV** con cables, conectores y pulsos, la dirección lista para copiar y una regleta de lecturas. Cuando el servidor se apaga, la banda se vuelve grafito, los cables se cortan y las cifras pasan a guiones. El resto de secciones son módulos del mismo equipo: raíles con título corto, divisores de 1 px, puertos repetibles y tipografía Chivo / Chivo Mono.

La dirección se eligió entre siete candidatas del mundo doméstico (receptor de alta fidelidad, teletexto, cuadro eléctrico, mesa de VU, bahía de parcheo, guía impresa y etiquetas de cinta). Se descartó disfrazar la app de retro o de panel de administración; los controles siguen siendo estándar y reconocibles, con foco, teclado y estados.

## Marca «Emisora»

El logo anterior de cámara se sustituyó por una marca diseñada desde cero, a petición del usuario. El símbolo es una **V trazada como cable de parcheo**: dos terminales redondeados —entrada y salida— y dos arcos de emisión que salen del terminal derecho. La palabra es **«VibeDLNA»** en Chivo ExtraBold, en caja baja; en la interfaz el símbolo va sin caja y hereda el color del texto, mientras que el icono de app y el favicon usan una caja naranja con el símbolo en tinta.

La marca está integrada en la cabecera, el nodo del servidor, el favicon y el icono de app. El kit completo (símbolo, iconos, bloques horizontales transparentes, hoja de marca y reglas) está en [`brand/`](../brand/README.md) y la implementación React en `src/components/brand.tsx`. La app WinForms y el mockup antiguo conservan todavía el icono anterior.

## Librerías y técnica

| Pieza | Uso en el rediseño |
|---|---|
| **shadcn/ui sobre Radix** (`radix-ui`) | Button, Badge, Dialog, AlertDialog, Input, Label, Switch, Tabs, Tooltip y Kbd, reestilizados como teclas, balancines y campos de instrumento. |
| **cmdk** | Paleta de comandos con `Ctrl+K`, filtro propio sin acentos y navegación con teclado. |
| **Sonner** | Avisos apilables con acción «Deshacer», pausa al pasar el puntero y duración de 3 s. |
| **NumberFlow** (`@number-flow/react`) | Lecturas de biblioteca que se interpolan al cambiar de estado, tipo o carpeta. |
| **Magic UI · BorderBeam** | Trazador de señal alrededor del nodo del servidor, solo cuando está emitiendo. |
| **Motion** | Animación del haz; respeta `prefers-reduced-motion`. |
| **Lucide** | Iconos de trazo consistente. |
| **Tailwind CSS v4** | Tokens en `src/index.css` (dos temas y un pozo oscuro constante) y utilidades. |
| **Chivo Variable + Chivo Mono** (Fontsource) | Una grotesca para titulares, cuerpo y controles; mono solo para datos, rutas, horas y atajos. |
| **Vite 8 + TypeScript 7 + oxlint** | Desarrollo, build y lint. |

Se retiraron las tarjetas `Card` de shadcn y las fuentes Archivo / JetBrains Mono del prototipo anterior. El nombre VibeDLNA se conserva y el logo se rehízo desde cero.

## Ejecutar

Requiere Node.js 22 o superior y pnpm (probado con Node 26.15 y pnpm 11.21).

```powershell
pnpm install
pnpm dev
# http://localhost:5173
```

Compilación y vista previa de producción:

```powershell
pnpm build
pnpm preview --host 127.0.0.1 --port 4173
# http://127.0.0.1:4173/
```

Calidad:

```powershell
pnpm lint   # oxlint
pnpm build  # tsc -b && vite build
```

## Qué se puede probar

- **Inicio:** pulsa la llave **Detener / Encender**. El titular, la banda, los cables, los LED, el estado del enlace, las lecturas y el panel «Ahora en pantalla» cambian juntos. Con el servidor en espera, las cifras pasan a guiones y «Reescanear» queda deshabilitado.
- **Ruta de señal:** los nodos muestran el PC y sus carpetas, el servidor con su nombre y puerto, y el reproductor con lo que está viendo. En móvil la ruta se apila en vertical.
- **Alt+1…5:** atajos de canal para las cinco secciones (también anunciados en `aria-keyshortcuts` y en el `title` de cada pestaña).
- **Ctrl+K** o el botón de búsqueda: paleta con cmdk. Escribe `car`, `servidor`, `tema` o `zzzz`; flechas para moverte, Enter para ejecutar, Esc para cerrar y foco de vuelta al disparador.
- **Carpetas:** alta con Dialog (validación vacía y duplicado sin distinguir mayúsculas), baja con AlertDialog y **Deshacer** desde Sonner. Los interruptores de tipo de medio impiden apagar el último; su etiqueta también alterna. La lista se reparte en «Fuentes compartidas» y «Publicación».
- **Reproductores:** «Ahora en pantalla» con título, reproductor, tiempo y avance; equipos vistos con estado «Viendo»; y «Seguir viendo» con el avance que guarda cada reproductor.
- **Actividad:** Tabs de Radix para filtrar, búsqueda sin acentos ni mayúsculas, estado vacío contextual y registro de las acciones nuevas de la sesión.
- **Opciones:** nombre en la TV con preview en vivo, dirección, preferencias de arranque y energía, comprobación simulada de actualizaciones y enlaces a la base técnica.
- **Tema claro y oscuro:** persistente en `localStorage`; `?theme=light` o `?theme=dark` fuerza el inicial para capturas. El pozo de la bahía permanece oscuro en ambos.
- **Móvil:** cabecera compacta, carril de canales de 44 px con la pestaña activa a la vista y un degradado funcional que avisa de que hay más; ruta vertical; sin desbordamiento horizontal entre 320 y 1440 px.
- **Accesibilidad:** foco visible con offset, `aria-current`, `aria-pressed`, `aria-checked`, `role="status"` / `aria-live` para el estado, diálogos y paleta con foco atrapado por Radix y retorno de foco al cerrar; movimiento reducido desactiva pulsos, latidos y transiciones.

Son datos de ejemplo: agregar una carpeta no lee archivos reales, la comprobación de actualizaciones es simulada y no se accede a la red DLNA.

## Estructura

- `src/App.tsx`: estado, acciones, atajos, comandos y composición.
- `src/lib/dlna.ts`: tipos, datos de ejemplo y cálculos de biblioteca.
- `src/lib/theme.ts`: tema inicial y persistencia.
- `src/components/chrome.tsx`: cabecera con canales, estado y utilidades; pie con la nota de prototipo.
- `src/components/brand.tsx`: símbolo vectorial «Emisora» (`BrandMark`, monocromo con `currentColor`).
- `src/components/ui-bits.tsx`: Panel, raíl, cabecera de página, registro y estados vacíos.
- `src/components/pages/`: Inicio (banda, bahía, ruta de señal, lecturas), Carpetas, Reproductores, Actividad y Opciones.
- `src/components/command-menu.tsx`: paleta con cmdk y filtro propio.
- `src/components/folder-dialogs.tsx`: Dialog de alta y AlertDialog de baja.
- `src/components/ui/`: primitivas reestilizadas (botones, campos, interruptores, pestañas, diálogos, tooltips, Kbd, Sonner, BorderBeam).
- `src/index.css`: tokens de los dos temas y del pozo, tipografía, foco, scrollbars, animaciones de señal y ajustes de Sonner/cmdk.
- `public/`: `favicon.svg`, `favicon-32.png` y `apple-touch-icon.png` de la marca nueva.
- `screenshots/`: capturas reales del prototipo en ejecución.
- `../brand/`: kit de marca (SVG, PNG, hoja de marca y guía).

## Validación realizada

- `pnpm lint`: **0 advertencias, 0 errores**.
- `pnpm build`: correcto.
- **79 comprobaciones de interacción** en Chrome headless con CDP sobre la vista previa de producción: carga y tema, **marca nueva en cabecera, nodo del servidor y favicon**, tecla de servidor encendido/apagado, ruta y enlace, lecturas NumberFlow, Alt+1–5, Ctrl+K/Esc, foco de la paleta, búsqueda `car` y contador «2 de 11 comandos», comandos con Enter, navegación, Tabs, búsqueda, tema claro, validación de carpeta vacía y duplicada, **foco devuelto** al cerrar el alta y la baja, AlertDialog con Deshacer, **reinicio automático del servidor al deshacer la última baja**, switches y etiquetas, actualización simulada, navegación móvil y **0 errores de consola**.
- **154 comprobaciones de matriz responsive**: 10 anchos (320, 360, 390, 768, 834, 900, 1024, 1280, 1366 y 1440 px) × 5 secciones, verificando título, ausencia de desbordamiento de página, titular dentro de su caja y cabecera de una fila desde 1280 px. Todo correcto, sin errores de consola.
- Capturas revisadas en ambos temas y en móvil; están en `screenshots/`: `inicio-oscuro.png`, `inicio-claro.png`, `inicio-espera-claro.png`, `inicio-1280.png`, `paleta-oscuro.png`, `paleta-car-oscuro.png`, `paleta-claro.png`, `carpetas-oscuro.png`, `carpetas-claro.png`, `reproductores-oscuro.png`, `actividad-oscuro.png`, `actividad-busqueda-claro.png`, `opciones-oscuro.png`, `opciones-claro.png`, `agregar-carpeta.png`, `quitar-carpeta.png`, `notificacion-claro.png`, `movil-oscuro.png` y `movil-claro.png`. Son capturas reales del build de producción tomadas con Chrome headless (1440×950 a página completa, 1280×900 y 390×844), no montajes; el único recurso de marca es el símbolo vectorial nuevo «Emisora» y la tipografía Chivo/Chivo Mono.
- El detector mecánico de Impeccable deja **3 avisos no bloqueantes**: 2 de `nested-cards` sobre la heurística de las bandas a sangre con controles dentro (no hay tarjetas anidadas en el DOM) y 1 de `layout-transition: transition: height` procedente del CSS inyectado por Sonner. No hay avisos de texto pequeño, contraste, kickers ni animación de layout en código propio.
- **Revisión independiente:** la primera pasada señaló cuatro defectos materiales (ruta en 768–1024, titular de Reproductores en 320–360, retorno de foco en diálogos y reinicio del servidor al deshacer la última baja); todos se corrigieron y quedaron cubiertos por las pruebas. La segunda pasada los dio por resueltos y emitió veredicto **`ship`** sin hallazgos materiales pendientes.

## Límites y siguiente paso

No hay backend ni puente con VibeDLNA: el prototipo vive en el navegador y usa estado en memoria. No se probó en una TV física ni en WebView2. Para integrarlo de verdad habría que exponer una API local desde la app (carpetas, actividad, ajustes, actualizaciones y control del servidor) y decidir si se muestra en una ventana **WebView2** o si se inicia una migración de interfaz. La app WinForms actual y el mockup de `mockups/ui-integracion/` siguen intactos y conservan el icono anterior; portarles la marca «Emisora» queda pendiente.
