<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <b>Español</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets-logo/rustywallpaper-lockup-for-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets-logo/rustywallpaper-lockup-for-light.svg">
    <img src="assets-logo/rustywallpaper-lockup-for-light.svg" alt="RustyWallpaper" width="560">
  </picture>
</p>

<p align="center">
  <b>Fondos de pantalla animados para Windows 10 y 11, creados desde cero en Rust.</b><br>
  Vídeo, imágenes fijas, GIF, páginas web y escenas Wallpaper Engine detrás de los iconos de tu escritorio.<br>
  Un estudio para cada pantalla, 31 widgets de escritorio y una mirada en vivo a lo que está haciendo el motor.
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>272 MB</h3>memoria privada para vídeo 4K en tres pantallas<br><sub>frame-rust 2.3.3: 1.877 MB</sub></td>
    <td align="center" width="25%"><h3>31</h3>widgets de escritorio<br><sub>relojes, hora mundial, ecualizador, estadísticas del sistema</sub></td>
    <td align="center" width="25%"><h3>12</h3>idiomas de estudio<br><sub>turco, alemán, hindi, malayalam, gujarati y más</sub></td>
    <td align="center" width="25%"><h3>5</h3>tipos de fondos de pantalla<br><sub>vídeo, imagen, GIF, página web, escena</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/latest"><img src="https://img.shields.io/github/v/release/pham-noah/rustywallpaper?style=for-the-badge&logo=github&color=FF6A1F" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-native-171717?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-2EA44F?style=for-the-badge" alt="Licencia MIT"></a>
  <a href="https://discord.gg/tz42eZyNtD"><img src="https://img.shields.io/badge/Discord-join-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Join the Discord"></a>
</p>

<p align="center">
  <a href="https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-setup-x64.exe"><img src="https://img.shields.io/badge/Download_for_Windows-FF6A1F?style=for-the-badge&logo=windows11&logoColor=white" alt="Download the installer"></a>
  <a href="https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-x64.zip"><img src="https://img.shields.io/badge/Portable_zip-232326?style=for-the-badge" alt="Download the portable zip"></a>
</p>

<p align="center">
  <img src="docs/screenshots/studio-installed.png" alt="RustyWallpaper studio: the installed wallpaper library, the active video wallpaper and its inspector" width="100%">
</p>

<p align="center">
  <a href="#install"><b>Instalación</b></a> ·
  <a href="#what-it-does"><b>Qué hace</b></a> ·
  <a href="#screenshots"><b>Capturas de pantalla</b></a> ·
  <a href="#benchmarks"><b>Pruebas de rendimiento</b></a> ·
  <a href="#under-the-hood"><b>Bajo el capó</b></a> ·
  <a href="#build"><b>Compilación</b></a>
</p>

<a id="install"></a>
## Instalación

> **Necesidades:** Windows 10 (versión 2004 o posterior) o Windows 11, x64 y una GPU Direct3D 11. Los fondos de pantalla web utilizan WebView2.

Descargue desde la [versión v0.5.3](https://github.com/pham-noah/rustywallpaper/releases/tag/v0.5.3):

| [Instalador](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-setup-x64.exe) | [Zip](https://github.com/pham-noah/rustywallpaper/releases/download/v0.5.3/rustywallpaper-0.5.3-x64.zip) |
|---|---|
| `rustywallpaper-0.5.3-setup-x64.exe` | `rustywallpaper-0.5.3-x64.zip` |
| Instalación por usuario en `%LOCALAPPDATA%\Programs\RustyWallpaper`, acceso directo al menú Inicio, icono de escritorio opcional y una entrada de desinstalación. Sin derechos de administrador. | Descomprima en cualquier lugar y ejecute `rustywallpaper.exe`. Mantenga juntos `rustywallpaper.exe` y `rustywallpaper-engine.exe`; el estudio inicia el motor por sí mismo. |

> Su biblioteca y configuración en `%LOCALAPPDATA%\RustyWallpaper` sobreviven a una desinstalación. Los binarios no están firmados en código, por lo que SmartScreen puede preguntar una vez.

## Lo más destacado

| Fondos de pantalla y escenas | Pantallas y listas de reproducción | Controles de reproducción |
|---|---|---|
| Vídeo, imágenes fijas, GIF, páginas web y escenas Wallpaper Engine, en una sola biblioteca. Funciona detrás de Explorer y en modo shell de rustyfiles. | Fondos de pantalla y listas de reproducción por pantalla, diseños Clone and Span, un mapa de monitor y un selector de fondos de pantalla en <kbd>Win</kbd>+<kbd>T</kbd> desde cualquier lugar. | 31 widgets de escritorio, 4 modos de ajuste, transiciones, velocidad, audio, límite de fotograma, reglas de pausa, fondo de pantalla día/noche y color de acento. |

- **Un estudio que muestra el estado.** La pastilla de la barra de título dice qué fondo de pantalla está activo y por qué está en pausa. Pase el cursor sobre él para ver cada pantalla.
- **Teclado.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> o <kbd>F1</kbd> abre la paleta de comandos; <kbd>Win</kbd>+<kbd>T</kbd> abre el selector de fondos de pantalla de pantalla completa.
- **Una página de rendimiento con números reales.** CPU del motor en vivo (% de un núcleo), memoria, velocidad actual, recuento de decodificadores y tiempo de actividad, con un seguimiento de un minuto y el ajuste preestablecido que esta PC puede manejar.
- **Copias más ligeras para videos pesados.** Haga una copia ffmpeg más pequeña, reprodúzcala en lugar del original y mantenga el original intacto.
- **Escenas que son realmente editables.** Las escenas Wallpaper Engine `.pkg` se ejecutan con sus capas, efectos, partículas y scripts; Las propiedades del usuario de la escena se editan en el Inspector.
- **Memoria en vídeo 4K.** Un vídeo 4K en tres pantallas utiliza entre 272 y 273 MB de memoria privada aquí, frente a los 1877 MB del canal libmpv de frame-rust; consulte [Puntos de referencia](#benchmarks).
- **Más controles.** Reglas de pausa automática, reglas de batería y sesión remota, horarios de día/noche, reproducción aleatoria y en bucle de listas de reproducción, exportación e importación de un archivo de configuración.

<a id="screenshots"></a>
## Capturas de pantalla

| Widgets | Pantallas |
|:---:|:---:|
| <img src="docs/screenshots/studio-widgets.png" alt="Widgets page: active desktop widgets and live previews" width="100%"> | <img src="docs/screenshots/studio-displays.png" alt="Displays page: monitor map and per-display wallpaper cards" width="100%"> |
| **31 widgets:** relojes, hora mundial, tarjetas de ecualizador, editor de diseño y vistas previas en vivo. | **Cada monitor por sí solo:** mapee el diseño, asigne un fondo de pantalla por pantalla y luego arrastre los fondos de pantalla al mapa. |
| **Preferencias** | **Rendimiento** |
| <img src="docs/screenshots/studio-preferences.png" alt="Preferences page: appearance, playback and lighter copies" width="100%"> | <img src="docs/screenshots/studio-performance.png" alt="Performance page: live engine trend and playback presets" width="100%"> |
| Color de acento, fuente, tamaño de texto, animaciones, transiciones, reproducción y copias más ligeras. | Seguimiento de memoria y CPU en vivo, ajustes preestablecidos de calidad, velocidad de fotogramas, tamaño de renderizado y regulador de calidad. |

<a id="what-it-does"></a>
## Qué hace

- **Elija fondos de pantalla.** Vídeos, imágenes fijas, GIF, páginas web y escenas Wallpaper Engine `.pkg`. Agréguelos con **+ Agregar** o suelte archivos o carpetas en la ventana; se quedan en `%LOCALAPPDATA%\RustyWallpaper\library`.
- **Aplicar y organizar.** Coloque el fondo de pantalla seleccionado en la pantalla con **Aplicar**. Cada pantalla puede tener su propio fondo de pantalla o lista de reproducción, con modos **Clonar** y **Span** también.
- **Sintonizar la reproducción.** Ajustar, rellenar, estirar y centrar; velocidad de reproducción; transiciones de fundido cruzado o de revelación de círculos; cinco ajustes visuales; audio; límite de velocidad de fotogramas; reglas de pausa; papel pintado día/noche; color de acento.
- **Usa widgets.** 31 widgets de escritorio, incluidos relojes, hora mundial y un ecualizador. Elija el diseño compartido o el propio fondo de pantalla, luego edite la vista previa y la posición de un widget.
- **Control desde el teclado.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> o <kbd>F1</kbd> abre la paleta de comandos: escriba el nombre de un fondo de pantalla y presione <kbd>Enter</kbd> para aplicarlo, o elija un comando de estudio como **Ir a Preferencias** o **Silenciar/activar sonidos**. <kbd>Win</kbd>+<kbd>T</kbd> abre el selector de fondos de pantalla en cualquier lugar.
- **Rendimiento.** La página se abre con una tarjeta de costo en vivo: CPU del motor (% de un núcleo) durante el último minuto, velocidad actual, memoria, decodificadores y tiempo de actividad, con la calidad preestablecida que admite esta PC.
- **Copias más claras.** Haga una copia ffmpeg más clara para videos de gran tamaño y reprodúzcala en su lugar.
- **Deshacer errores.** Eliminar o borrar una lista de reproducción, eliminar un elemento de la lista de reproducción y restablecer los valores predeterminados deja un brindis para deshacer de seis segundos.
- **Mantenga una configuración portátil.** Asigne fondos de pantalla, guarde una lista de reproducción, exporte un archivo de configuración e impórtelo en otra PC. La verificación de actualizaciones solo informa una versión más reciente; nada se descarga ni se instala solo.

<details>
<summary><b>Todas las funciones en detalle</b></summary>

**Fondos de pantalla.** Archivos de vídeo, imágenes fijas y GIF; páginas web (`.html` o una carpeta con un `project.json` de tipo `web`); Escenas Wallpaper Engine (un archivo `.pkg` o una carpeta de escenas). Cada entrada de la biblioteca lleva una insignia amable y muestra su tamaño al pasar el mouse.

**Pantallas y listas de reproducción.** Cada pantalla tiene su propio fondo de pantalla o lista de reproducción; **Clonar** llena cada pantalla con un fondo de pantalla y **Span** extiende uno a través de ellas. La página Pantallas asigna cada monitor y enumera las tarjetas de fondo de pantalla; arrastre una tarjeta a un monitor para darle ese fondo de pantalla. Las listas de reproducción se reproducen en orden o aleatoriamente.

**Reproducción.** Los modos de ajuste rellenan, ajustan, estiran y centran; velocidad; transiciones de fundido cruzado o revelación de círculos y su duración; cinco ajustes visuales (brillo, contraste, saturación, tono, nitidez); volumen de audio y silencio; límite de velocidad de fotogramas; reglas de pausa para una aplicación de pantalla completa, una aplicación enfocada, una pantalla cubierta, energía de la batería, una sesión remota y un horario de día/noche.

**Widgets.** 31 widgets de escritorio, incluidos relojes, hora mundial, ecualizador y estadísticas del sistema. Elija el diseño compartido o el propio fondo de pantalla, edite las propiedades del widget seleccionado con una vista previa en vivo al lado del editor, arrastre su posición y bloquéelos en su lugar.

**Rendimiento.** Una tarjeta de costo en vivo muestra la CPU del motor como una proporción de un núcleo muestreado cada 2 s durante el último minuto, la memoria privada en comparación con el total, la velocidad actual, el recuento de decodificadores, el tiempo de actividad y la calidad preestablecida que admite el nivel de esta PC.

**Paleta de comandos.** <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> o <kbd>F1</kbd> lo abre. Escriba para filtrar fondos de pantalla y comandos: cada página, Aplicar, pausar, silenciar, restaurar el escritorio, actualizar la biblioteca, la carpeta de la biblioteca, agregar fondo de pantalla, modos de ajuste, configuración de animación y restablecer preferencias. Las teclas de flecha se mueven, <kbd>Enter</kbd> ejecuta la fila, <kbd>Esc</kbd> se cierra.

**Copias más claras.** Haga una copia ffmpeg más pequeña de un video de gran tamaño con una configuración preestablecida o personalizada, reprodúzcala en lugar del original y mantenga el original intacto. La codificación se ejecuta con una prioridad inferior a la normal en la mitad de los núcleos y pregunta primero cuando se le solicita.

**Escenas y web.** La escena o proyecto web seleccionado enumera sus propiedades `project.json` en el Inspector (interruptores, opciones, texto, colores, controles deslizantes). Las ediciones se guardan en `web-props.json` y se envían al motor. Los fondos de pantalla web y de escenas se pausan mientras las ventanas los cubren.

**Archivos de configuración.** Exporte configuraciones de escritura, perfiles de widgets, listas de reproducción, favoritos y la lista de bibliotecas a un archivo JSON; Importar los vuelve a cargar e informa los medios que faltan.

**Diagnóstico.** `studio.log`, `crash.log` y `glass.log` se ubican en `%LOCALAPPDATA%\RustyWallpaper`; Las preferencias tienen **Abrir carpeta de registro** y el repositorio incluye formularios de problemas de errores y funciones.

</details>

### Nuevo en 0.5.3

- Preferences tiene un carril de categorías en el estilo RustyFiles: Apariencia, Playback, Desktop, Automation, Configuración avanzada y About, cada uno con páginas y tarjetas. El cuadro de búsqueda en el riel encuentra una configuración por su nombre o descripción y salta a la tarjeta.
- Performance muestra sólo los números, los gráficos y el coste en vivo. Los diales de reproducción se movieron a Preferences > Playback > Velocidad de cuadros, tamaño y memoria, y las reglas de cuándo pausar a Preferences > Pausa.
- La página Displays vuelve a desplazarse a sus controles inferiores.
- Arrastrar un fondo de pantalla a una pantalla resalta la pantalla debajo del puntero y un fondo de pantalla nunca antes mostrado se aplica en la primera caída.

### Nuevo en 0.5.2

- Todo el estudio habla 12 idiomas: turco, alemán, español, francés, portugués brasileño, ruso, chino simplificado y tradicional, japonés, hindi, malayalam y gujarati. Sigue al `language` de `look.json`, luego al `--lang`, luego al Windows; Los idiomas desconocidos vuelven al inglés.
- El estudio sigue el estilo `look.json` de rustyfiles: tema y colores, acento, tamaño de fuente y texto, idioma, material de ventana y HyperGlass. Sin un archivo, todavía lee un RustyFiles `settings.toml` más antiguo. Se admite Windows 10 2004 y posteriores, con una ventana sólida donde Mica no está disponible.
- Los fondos de pantalla web y de escenas se detienen mientras las ventanas los cubren, y una salida completamente cubierta no avanza cuadros. Los monitores visibles en un renderizador comparten una decodificación y un único avance.
- La pestaña de vidrio seleccionada obtiene una lente más clara y queda plana cuando la ventana está maximizada.
- Las copias más claras se codifican con una prioridad inferior a la normal en la mitad de los núcleos y aparece una confirmación antes de realizar una copia cuando se solicita.
- El costo en vivo informa la CPU propia del motor y la memoria privada como parte de esta PC, con RAM total y recuento de núcleos.
- Diagnóstico: `studio.log`, `crash.log` y `glass.log`, un botón Abrir carpeta de registro y formularios de características y errores de GitHub.
- La detección de shell clásica de Windows 10 está arreglada, por lo que un Progman que perdió su DefView todavía cuenta como shell.
- El README tiene una nueva página principal con un logotipo, capturas de pantalla y aspectos destacados, traducido a los 12 idiomas.

### Novedades de 0.5.1

- La pastilla de la barra de título dice por qué el fondo de pantalla está en pausa ("Pausado · pantalla completa en esta pantalla", "Pausado · pausado por regla de aplicación") y enumera cada pantalla al pasar el mouse.
- Los mosaicos de la biblioteca llevan una insignia de tipo (vídeo, escena, web, GIF, imagen) con el tamaño del archivo al pasar el mouse.
- **Ctrl+K** abre la paleta de comandos al lado de **Ctrl+Shift+P**; escribir el nombre de un fondo de pantalla lo muestra y Enter lo aplica. Agrega Ir a pantallas y silenciar/activar sonidos.
- Eliminar o borrar una lista de reproducción, eliminar un elemento de la lista de reproducción y restablecer los valores predeterminados dejan un brindis con Deshacer durante seis segundos.
- En la página Pantallas, la tarjeta Fondos de pantalla que se encuentra encima del mapa se puede arrastrar: suelte un fondo de pantalla en un monitor para darle esa visualización.
- El rendimiento se abre con una tarjeta de costos en vivo: la propia CPU del motor se muestrea cada 2 s como un seguimiento de barra durante el último minuto, y la calidad preestablecida que admite el nivel de esta PC con un solo clic.
- Una biblioteca vacía invita a dejarla en lugar de quedarse en blanco.

<a id="benchmarks"></a>
## Pruebas de rendimiento

Medido el 25 de diciembre de 2026 en esta máquina: **i7-7700K, GTX 1080, 16 GB de RAM, tres pantallas que abarcan 5040×1920**. Cada ejecución se estableció antes de una muestra de 10 s. La CPU es la parte de un núcleo; La memoria son bytes privados.

| Carga de trabajo, tres resultados | CPU RustyWallpaper | MB privado RustyWallpaper | CPU frame-rust 2.3.3 | MB privado frame-rust |
|---|--:|--:|--:|--:|
| Vídeo 4K | **12.0 / 12.4%** | **272 / 273** | 16.9% | 1,877 |
| Escena animada `.pkg` de 2 capas. | 2.7 / 2.7% | 157 | 1.4 / 1.6% | 149 |
| Escena estática `.pkg` de 2 capas. | 0.4 / 0.6% | 147 | 0.0 / 0.3% | 145 |

- Dos ejecuciones de cada uno. La fila de vídeo de frame-rust usa su `libmpv-2.dll` incluida (libmpv 2.7), backend `gpu-next-zero-copy`, decodificación por hardware en las tres salidas: 16.9 % y 1877 MB privados, frente a 12.0-12.4 % y 272-273 MB aquí.
- Ambos estacionan una escena fija después de su primer fotograma: una pintura, GPU inactiva, conjunto de trabajo recortado y luego nada hasta que algo cambia. frame-tools espera eventos; Este motor se despierta dos veces por segundo para mirar.

<details>
<summary><b>Cada medida y cómo se tomó.</b></summary>

Mismas escenas, trabajando en memoria privada (30 fps, 3 salidas):

| Programa | Conjunto de trabajo MB | Privada MB |
|---|---|---|
| Motor RustyWallpaper, `.pkg` animada | 19 / 20 | 157 |
| Motor RustyWallpaper, `.pkg` fija | 4.6 | 147 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` animada | 20 / 20 | 149 |
| frame-rust 2.3.3 `frame-tools run-scene`, `.pkg` fija | 2 / 4 | 145 |

Escena real Wallpaper Engine: "Stray Feline" (Taller 3085606089: 13 capas, 2 efectos, 2 sistemas de partículas, 1 títere, 8 guiones), 30 fps, 70 s asentados, luego 5 muestras de 8 s, mediana (rango):

| Programa | Pantallas (resolución) | CPU (% de un núcleo) | Conjunto de trabajo MB | Privada MB |
|---|---|---|---|---|
| frame-rust 2.3.3 `frame-tools run-scene` | 1 (1920x1080) | 6.2 (1.4-12.6) | 45-46 | 254 |
| Motor RustyWallpaper | 1 (1920x1080) | 8.3 (3.9-14.2) | 26-29 | 260 |
| frame-rust 2.3.3 `frame-tools run-scene` | 3 (5040x1920) | 7.4 (5.2-10.3) | 68 | 289 |
| Motor RustyWallpaper | 3 (5040x1920) | 6.2 (3.7-11.2) | 37-43 | 290-294 |

- Los dos cubren todas las pantallas por defecto. Las filas de una pantalla usan el ajuste propio de cada motor: frame-rust `--monitor`, este motor `behavior.only_output` = `"primary"` (la opción de salida única del estudio, que también acepta la identidad estable de una pantalla). Un nombre que no coincide cae a todas las salidas. frame-tools iba con `--fps 30 --no-pause --mute`, este motor con sus 30 fps por defecto.
- La espera fija es importante para el conjunto de trabajo: este motor lo ajusta después del arranque y luego cada 60 s, por lo que una muestra tomada 12 s después del lanzamiento lee su conjunto de trabajo previo al ajuste (191-195 MB en tres pantallas) en lugar de su constante 37-40 MB.
- Los rangos de CPU son amplios y se superponen; Los espacios entre los dos motores están dentro de la extensión de esta escena. La memoria privada está cerca: después del primer cuadro de una nueva escena, este motor recolecta la basura del script y recorta el conjunto de trabajo (como lo hace frame-tools durante la carga). Eso movió la cifra de tres pantallas de 299-301 MB a 290-294 MB frente a los 289-294 MB del frame-tools; la cifra de una sola pantalla no se movió (259 antes y después), así que trate la ganancia de tres pantallas como pequeña. Una pantalla: 260 MB frente a los 254 del frame-tools.
- Wallpaper Engine en sí (`wallpaper64.exe`) no está instalado aquí, así que su fila no se puede medir. El README de frame-rust pone la misma escena en un Ryzen 9 8945H / Radeon 780M a 1080p30 (otra máquina) en 44.9 MB de conjunto de trabajo / 226.0 MB privados para frame-rust y 202.3 / 308.6 MB para Wallpaper Engine.

</details>

## Uso

- **Agregue fondos de pantalla** con **+ Agregar** o soltando archivos o carpetas en la ventana.
- **Aplicar** coloca el fondo de pantalla seleccionado en la pantalla. Cada pantalla puede tener su propio fondo de pantalla o una lista de reproducción; Los modos Clonar y Span también funcionan.
- <kbd>Win</kbd>+<kbd>T</kbd> abre el selector de fondos de pantalla de pantalla completa desde cualquier lugar. El icono de la bandeja devuelve el estudio.
- **Preferencias:** transición de fundido cruzado o de revelación de círculos, velocidad, ajuste, cinco ajustes visuales, audio, reglas de pausa y límite de fps, fondo de pantalla día/noche, color de acento, verificación de inicio y actualización.
- **Extras:** 31 widgets de escritorio, propiedades de usuario de escena editadas en el Inspector, una copia "ligera" de ffmpeg para videos de gran tamaño, ajustes preestablecidos de calidad y contadores en vivo en la página de Rendimiento.
- La verificación de actualización solo informa una versión más reciente; nada se descarga ni se instala solo.

## Límites

- Sin taller ni navegador comunitario; compartir una configuración significa enviar los archivos multimedia con un archivo de configuración exportado.
- Los proyectos Wallpaper Engine de tipo aplicación no se ejecutan; Los proyectos web y de escena sí lo hacen.
- Construido y probado en Windows 11 x64. En Windows 10, el estudio vuelve al aspecto Solid y aún no se ha ejecutado en hardware Windows 10 real.

<a id="under-the-hood"></a>
## Bajo el capó

<details>
<summary><b>Teclado</b></summary>

| Llaves | Acción |
|---|---|
| <kbd>Win</kbd>+<kbd>T</kbd> | Selector de fondos de pantalla, desde cualquier lugar; <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>W</kbd> también funciona cuando otra aplicación posee Win+T |
| <kbd>Ctrl</kbd>+<kbd>K</kbd>, <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> o <kbd>F1</kbd> | Paleta de comandos (fondos de pantalla y comandos de estudio) |
| <kbd>/</kbd> | Centrar la búsqueda en la biblioteca (fuera de un campo de texto) |
| <kbd>Space</kbd> | Pausa o reanuda la reproducción del fondo de pantalla (fuera de un campo de texto) |
| <kbd>Esc</kbd> | Cierre la paleta, un menú o un cuadro de diálogo y borre el campo de búsqueda |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Enter</kbd> | Mover y elegir en la paleta de comandos |

</details>

<details>
<summary><b>Diseño del proyecto</b></summary>

| Camino | lo que contiene |
|---|---|
| `src/` | El estudio: la ventana GPUI (`studio.rs`), páginas y controles (`ui/`), las 12 traducciones de UI (`i18n.rs`, `i18n/`), el lector `look.json` y el cliente del motor |
| `vendor/litewall/` | El motor: controlador `runtime/`, reglas compartidas `core/` (ajuste, pausa, listas de reproducción, widgets), sondas y host de escritorio `win/`, decodificador `media/` Media Foundation y presentador D3D11. |
| `vendor/frame-rust/` | Cajas vendidas para escenas y fondos de pantalla web: `scene`, `render`, `script`, `audio`, `pkg`, `web` |
| `tools/`, `installer/` | `package_addon.py` crea el archivo zip de lanzamiento; `make_installer.py` y `rustywallpaper.iss` crean el archivo ejecutable de instalación |
| `release/identity.json` | URL de repositorio y verificación de actualizaciones compiladas en el motor |

</details>

<details>
<summary><b>Variables de entorno</b></summary>

| Variable | Efecto |
|---|---|
| `RUSTYFILES_LOOK` | Camino del `look.json` a seguir; rustyfiles lo configura cuando inicia el complemento |
| `RUSTYWALLPAPER_ENGINE` | Ruta del motor exe que inicia el estudio (predeterminado: al lado del exe del estudio) |
| `RW_PAGE` | Página en la que se abre el estudio: `0` instalado, listas de reproducción de `1`, preferencias de `2`, rendimiento de `3` |
| `RW_DEBUG` | Registro de depuración: tiempos por cuadro del motor y líneas adicionales en `studio.log` |
| `RUST_LOG` | Filtro de registro para el estudio (`off`, `error`, `warn`, `info`, `debug`, `trace`) |
| `RUSTYFILES_GLASS_STATS` | Líneas de estadísticas de HyperGlass (también activa el registro de depuración) |
| `RW_STUDIO_ALLOW_MULTI` | Permitir un segundo proceso de estudio |

</details>

<details>
<summary><b>Cómo se hace</b></summary>

El estudio es un programa Rust dibujado con GPUI mediante gpui-kit. El motor es un programa Rust independiente que el estudio inicia y conduce a través de una tubería local. GitHub Actions crea ambos archivos binarios y ejecuta las pruebas principales y las pruebas del servidor web en cada inserción; una etiqueta crea el zip y el instalador y los adjunta al lanzamiento.

Los puntos de referencia son ejecuciones medidas en la máquina mencionada anteriormente. Las filas frame-rust provienen del propio binario `frame-tools` de frame-rust en el mismo cuadro; la fila Wallpaper Engine está citada del archivo README de frame-rust, como dice la nota de Benchmarks.

</details>

## Estado

0.5.3 es la versión actual. Construido y probado en Windows 11 x64; en Windows 10, el estudio vuelve a una ventana sólida y aún no se ha ejecutado en el hardware Windows 10. Los informes de errores y las solicitudes de extracción son bienvenidos.

<a id="build"></a>
## Compilación

```
cargo build --release
```

Produce `rustywallpaper.exe` (el estudio, el paquete raíz) y `rustywallpaper-engine.exe` (`litewall-runtime`). `python tools/make_installer.py --version 0.5.3` construye el exe de instalación con esos dos binarios (necesita Inno Setup 6); `python tools/package_addon.py` construye el zip. `--selector`, `--resident`, `--export-setup` e `--import-setup` son las opciones del estudio; `rustywallpaper-engine.exe --status` imprime la compilación y el estado y `--help` enumera los comandos del motor.

## Comunidad

¿Preguntas, ideas o un fondo que merezca enseñarse? [Entra al Discord](https://discord.gg/tz42eZyNtD).

¿Quieres cambiar algo tú mismo? [CONTRIBUTING.md](CONTRIBUTING.md) tiene la compilación, las pruebas y las reglas de solicitud de extracción. ¿Usando un agente de codificación de IA? Apunte primero a [AGENTS.md](AGENTS.md).

## Gracias

[RustyFiles](https://github.com/gelenmedya/rustyfiles) establece el look: la paleta, los lavados HyperGlass y la regla `look.json`. [GPUI](https://gpui.rs) del editor Zed dibuja el estudio y [gpui-kit](https://github.com/longbridge/gpui-kit) proporciona sus controles. Las cajas vendidas de [frame-rust](https://github.com/aliumutidiz/frame-rust) agregan escenas, SceneScript, audio de escena, lectura de `.pkg`, el renderizador wgpu y fondos de pantalla web; sus licencias están en `THIRD_PARTY_NOTICES.md`. Construido con [windows-rs](https://github.com/microsoft/windows-rs) y otras cajas enumeradas en el archivo de bloqueo.

## Licencia

MIT; mira `LICENSE`. Los crates portados y sus licencias están en `THIRD_PARTY_NOTICES.md`.
