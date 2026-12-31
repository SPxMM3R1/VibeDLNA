# Las tres familias de librerías UI del video «Ban the AI Look»

**Referencia:** Griffin Wooldridge, «UI Libraries for Claude Code (Ban the AI Look)», YouTube, 7 de noviembre de 2026, 4:27.
**URL:** https://www.youtube.com/watch?v=zsCGS-Yzjnw
**Extraído:** 30 de diciembre de 2026, a partir de la transcripción, los capítulos y la descripción publicados por el autor. Los enlaces son los que aparecen en la descripción del video.

El video no recomienda una sola librería ni tres librerías sueltas: propone **tres familias** para dejar de construir cada componente desde cero. La idea central es que, cuando se le pide a un agente un *toast*, un menú de comandos o un estado de carga, lo inventa con estilos por defecto; las librerías le dan el comportamiento y el criterio de alguien más. VibeDLNA es una app WinForms, así que estas librerías **no se instalan** en la app de escritorio: se tomaron como referencia para su diseño nativo y el mockup de `mockups/ui-integracion/`. El prototipo web separado de `web-prototype/` **sí usa las librerías reales** (shadcn/ui sobre Radix, cmdk, Sonner, NumberFlow y Magic UI BorderBeam).

## Capítulos

| Minuto | Capítulo |
|---|---|
| 0:00 | Intro: el problema de construir todo desde cero |
| 0:30 | 1. Foundations (shadcn/ui, Base UI, Radix) |
| 1:25 | 2. Specialists (Sonner, Vaul, cmdk) |
| 2:12 | The pick-ui-library Skill |
| 2:27 | 3. Design Components |
| 3:40 | The One-Standout Rule |
| 3:56 | How to Get Claude to Use Them |
| 4:17 | Final Thoughts |

## 1. Fundamentos

Son las bases de comportamiento y accesibilidad: navegación con teclado, foco, interacción y estructura. El video dice que primero se resuelve el comportamiento y después el estilo; esta familia sirve para la mayor parte de la app (botones, campos, diálogos, menús, pestañas).

| Librería | Enlace | Qué aporta según el video |
|---|---|---|
| **shadcn/ui** | https://ui.shadcn.com | Copia el código de los componentes al proyecto en vez de esconderlo en un paquete; el agente puede leerlo y modificarlo. Sirve de punto de partida, no de estilo final. |
| **Base UI** | https://base-ui.com | Componentes base sin estilos, con el comportamiento y la accesibilidad resueltos. |
| **Radix** | https://www.radix-ui.com | Primitivas de comportamiento, teclado, foco y accesibilidad para construir encima. |

**Advertencia del video:** el *shadcn* por defecto se ha vuelto un «look de IA» reconocible —mismo radio, mismo gris, mismas fuentes—. Hay que cambiar **radio, colores y tipografía**, porque son los tres rasgos que concentran la personalidad; por ejemplo, un radio más ajustado y una tipografía distinta pueden convertir los mismos componentes en otra cosa. Shadcn funciona bien porque el código queda dentro del proyecto y el modelo puede editarlo si conoce desde el principio la marca, los colores y las fuentes.

## 2. Especialistas

Son librerías que hacen **un solo componente** muy bien: los detalles que hacen que un producto se sienta terminado y que, según el video, la IA suele omitir.

| Librería | Enlace | Qué aporta según el video |
|---|---|---|
| **Sonner** | https://sonner.emilkowal.ski | Avisos (*toasts*): cómo se apilan, cómo se expanden al pasar el puntero y cómo entran y salen. Un *toast* hecho a mano suele apilarse o desaparecer antes de que se pueda leer. |
| **Vaul** | https://vaul.emilkowal.ski | Paneles deslizantes (*drawers*) que se arrastran desde abajo en móvil y se cierran con un gesto. Un *drawer* casero muchas veces no se puede arrastrar. |
| **cmdk** | https://cmdk.paco.me | Menús de comandos, como el buscador que se abre con `Cmd/Ctrl+K`. Un menú casero suele romperse en cuanto se intenta usar con el teclado. |
| **NumberFlow** | https://number-flow.barvian.me | Números que se animan cuando cambian —precios, cuentas, contadores— en lugar de saltar de golpe. |
| **pick-ui-library** | https://github.com/emilkowalski/skills | Skill de Emil Kowalski que le indica al agente qué librería usar según la necesidad, con una frase de por qué. Si el agente va a construirse su propio sistema de *toasts*, lo empuja a usar Sonner. |

## 3. Componentes de diseño

Son componentes ya estilizados que se copian al proyecto y se pueden editar. Sirven para dar acabado a momentos concretos, no para construir toda la interfaz.

| Librería / sitio | Enlace | Qué aporta según el video |
|---|---|---|
| **Beautiful UI** | https://beautifului.dev | Componentes pensados para interfaces de productos de IA: texto en streaming, tarjetas de aprobación cuando un agente pide permiso, vistas de diferencias y pantallas de agentes. Hecho por Turbo. |
| **Rare UI** | https://rareui.in | Momentos llamativos: botones animados, efectos de texto, fondos interactivos. Se instala con un comando y el código queda editable. |
| **Magic UI** | https://magicui.design | Más de 150 componentes animados gratuitos; está pensado para montarse sobre shadcn. |
| **Aceternity UI** | https://ui.aceternity.com | Efectos para páginas de aterrizaje: tarjetas 3D, haces de luz de fondo, marquesinas. Se instala con la CLI de shadcn o lo añade el agente. |
| **21st.dev** | https://21st.dev | Mercado de componentes publicado por distintos diseñadores; útil cuando se busca algo concreto sin comprometerse con una librería. |

## Reglas transversales del video

- **Un solo momento protagonista por página.** Un *hero* animado o un fondo interactivo pueden hacer que la página se sienta diseñada; diez de ellos hacen que todo brille y se mueva sin que nada destaque. Esa acumulación es el «siguiente look generado por IA».
- **Nombrar la librería en el prompt.** Decir «usa shadcn para los componentes y Sonner para los avisos» basta para que el agente la use.
- **Instalar el código en el proyecto** mediante la CLI o el registro de la librería, para que el agente lo pueda leer y el equipo lo pueda cambiar.
- **Automatizar la elección** con la skill *pick-ui-library* si no se quiere decidir en cada prompt.

## Cómo se traduce a VibeDLNA

VibeDLNA es una app WinForms (.NET 8) con controles propios pintados; no hay React ni un entorno web donde instalar shadcn, Radix, Sonner, Vaul, cmdk o NumberFlow. La adaptación hecha en `mockups/ui-integracion/` y en el código usa las mismas tres capas:

| Familia del video | Equivalente nativo en VibeDLNA |
|---|---|
| Fundamentos | Foco visible, estados pulsado/hover/foco/deshabilitado, teclado y accesibilidad en `ActionButton`, `ToggleSwitch`, `FilterPill`, `PowerButton`, `NavRail`, `RecordList` y `UiTextBox`; foco restaurado al cerrar diálogos. |
| Especialistas | `CommandPalette` con `Ctrl+K` (equivalente a cmdk), `Toast` con pausa y descarte (equivalente a Sonner) y `StatsCard` con interpolación de cifras (equivalente a NumberFlow). No se añadió un panel deslizante porque la app no tiene ese caso. |
| Componentes de diseño / identidad | La paleta tinta y magenta, la tipografía y los radios ya existentes; no se introdujeron gradientes, halos decorativos ni efectos repartidos. Un solo protagonista: el botón de encendido en Inicio; a nivel app, la paleta de comandos. |

El prototipo web separado de `web-prototype/` ya usa esas librerías directamente y, después, recibió un rediseño de identidad propia («Bahía de señal») que no copia ni la interfaz WinForms ni la estética del video. Su sistema visual está en [DESIGN.md](DESIGN.md). Mientras el producto siga siendo WinForms, la traducción nativa y el mockup son la referencia de diseño de la app de escritorio.

**Prototipo con las librerías reales:** [web-prototype/README.md](web-prototype/README.md) · **Sistema visual del prototipo:** [DESIGN.md](DESIGN.md) · **Mockup interactivo:** [mockups/ui-integracion/index.html](mockups/ui-integracion/index.html) · **Guía de UI para agentes:** [AGENTS.md](AGENTS.md) · **Traspaso:** [traspaso_vibedlna.md](traspaso_vibedlna.md)
