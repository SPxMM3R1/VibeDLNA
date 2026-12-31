---
version: 1
slug: "web-prototype"
primary_target: "web-prototype"
related_targets: []
---

# Superficie · Prototipo web VibeDLNA

## Modo y alcance

Operate. Rediseño total de la capa web `web-prototype/`: escritorio Windows primero, con adaptación responsive. Se conservan las cinco secciones y sus funciones, ambos temas, el logo y la base de librerías (shadcn/ui sobre Radix, cmdk, Sonner, NumberFlow, Magic UI). La app WinForms y su build no se tocan. Datos de ejemplo en memoria, sin backend.

## Hecho de producto que debe probar esta superficie

El PC de casa es la fuente; la TV es el destino. La sesión típica es breve: encender o comprobar el servidor, ver qué está pasando y, a veces, tocar una carpeta o un ajuste. La interfaz debe responder primero «¿está saliendo mi biblioteca hacia la TV?» y después dejar hacer lo frecuente sin buscar en un menú.

## Dirección elegida

**Bahía de señal.** VibeDLNA como una bahía de parcheo doméstica: el estado de emisión ocupa una banda naranja a sangre, debajo hay un pozo oscuro de instrumentos con el recorrido real de la señal (biblioteca del PC → nodo VibeDLNA → reproductor), y el resto de las pantallas son módulos de rack con la misma ficha de puerto, lecturas y llaves físicas. El panel de administración genérico y la cuadrícula de tarjetas quedan fuera.

Candidata 5 de 7 de la lista fundamentada: receptor de alta fidelidad (1), teletexto (2), cuadro eléctrico (3), mesa de VU (4), bahía de parcheo de red (5), guía impresa (6), etiquetas de cinta (7). La lista cruza hardware doméstico, gráfica de emisión, papel y objetos de red; la bahía gana porque convierte la promesa del producto —una ruta concreta entre dos aparatos— en la propia composición, y aguanta todas las secciones como módulos.

**Marca (actualizada el 2026-12-30):** el usuario descartó el logo anterior de cámara y pidió uno nuevo desde cero. La identidad es **«Emisora»**: una V dibujada como cable de parcheo entre dos terminales, con dos arcos de emisión en el terminal derecho. El símbolo es monocromo y va sin caja en la interfaz; la palabra es «VibeDLNA» en Chivo 800 y el icono de app es el símbolo en tinta sobre naranja. El kit está en `brand/` y la implementación web en `src/components/brand.tsx`.

### Challengers del seed

- **Espécimen tipográfico variable** — declinado. No identifica al usuario doméstico ni aclara una tarea de servidor. Se queda su disciplina: **escala de espécimen**, titulares y lecturas que son estructura, no etiquetas pequeñas sobre cajas.
- **Diagrama de metro de medianoche** — competitivo. Conserva la lectura de un recorrido único y legible; la bahía adopta su exigencia de ruta limpia. Alterno completo.
- **Atlas celeste** — declinado. Los archivos no son estrellas; la metáfora estorba la operación. Se queda su disciplina: **escala medida**, toda gráfica de datos lleva regla o leyenda que explique lo que representa.
- **Catálogo de personajes** — declinado. El tono lúdico no sirve a un servidor doméstico. Se queda su disciplina: **ficha de puerto uniforme**, un bloque de identidad repetible (conector, nombre, estado, lectura) en carpetas, equipos y registro.
- **J-card de casete** — competitivo. Fuerte identificación doméstica y buen gobierno del tiempo/avance; pierde en claridad para el estado del servidor. Alterno completo.
- **Cubierta de catálogo Factory/Saville** — competitivo. Alta claridad de datos y una gráfica protagonista; la identificación con el usuario es más estrecha. Alterno completo.

**Pick propio:** receptor de alta fidelidad. Es la dirección más cálida y reconocible del mundo doméstico, pero se acerca demasiado al objeto de audio y no ayuda a entender el enlace PC→TV; se queda como alterno.

## Contrato de dirección

**THESIS:** VibeDLNA no es un panel de administración: es una bahía de señal doméstica. La pantalla responde primero si el PC está emitiendo hacia la TV y por dónde va la señal; la cabecera con tarjetas flotantes se sustituye por una banda de emisión y un rack de instrumentos.

**OWN-WORLD:** Chasis de grafito y esmalte gris-verde, tipografía Chivo y Chivo Mono, campo naranja de emisión, pozo de instrumentos casi negro, cables y pulsos de señal, conectores, escalas, llaves rectangulares y fichas de puerto. Sin tarjetas redondeadas apiladas, sin degradados decorativos, sin halos.

**STORY:** Quien entra entiende en un vistazo que su PC está al aire y dónde está la llave para cambiarlo; ve el recorrido biblioteca → VibeDLNA → reproductor y tiene a mano copiar la dirección, reescanear y apagar. Debajo encuentra lo que se está reproduciendo y el registro; las otras cuatro secciones son módulos del mismo equipo, con las mismas lecturas y controles.

**FIRST VIEWPORT:** Cabecera de una fila desde 1280 px con marca, cinco canales y utilidades (dos filas por debajo; en móvil, carril horizontal con pista de desplazamiento). Debajo, banda naranja a sangre: «COMPARTIENDO EN LA RED» en escala de cartel y la llave grande del servidor a la derecha, que se invierte a oscuro cuando está en espera. Bajo la banda, pozo oscuro a sangre con el recorrido PC → VibeDLNA → TV (horizontal desde 1160 px, en columna por debajo), dirección y acciones, y una regleta de cuatro lecturas. El pliegue alcanza el arranque de «Ahora en pantalla» y «Últimos movimientos»; los paneles completos quedan a un desplazamiento corto.

**FORM:** Bahía de parcheo de red, candidata 5 de la lista fundamentada. Seed key `edc3c28b`. Levantada con la escala de espécimen (variable font), las escalas medidas (star atlas) y la ficha de puerto uniforme (catálogo de personajes); se descarta el disfraz retro y se mantienen controles estándar reconocibles.

**FINISH:** unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance.

## Decisiones abiertas

Ninguna de producto. El prototipo sigue simulado y sin backend; el mapeo a WebView2 queda para una fase posterior.
