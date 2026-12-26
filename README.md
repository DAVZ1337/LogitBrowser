# Logit Browser
## = !NAVEGAODR EN PRUEBAS, ESTE NAVEGADOR PUEDA QUE VAYA MAL Y SENTIRSE MUY VACIO¡ =
Navegador para Windows escrito en **Rust** con **CEF 158** (Chromium) en
modo Chrome runtime. Minimalista, oscuro, limpio y muy personalizable,
con **extensiones de Chrome** de verdad y bloqueo de anuncios activado
desde el primer arranque.

Sin cuentas, sin nube y sin telemetría: todo se guarda en local.

## Características

- **Interfaz minimalista estilo Helium**: barra limpia, pestañas,
  menú ⋮ y nada que sobre. Tema oscuro, negro puro o claro, color de
  acento a elegir, tamaño de interfaz y barra compacta.
- **Extensiones de Chrome**: página de extensiones (`chrome://extensions`),
  Chrome Web Store y extensiones desempaquetadas desde la carpeta
  `%APPDATA%\LogitBrowser\extensiones`.
- **uBlock incluido**: bloqueo de anuncios y rastreadores activado por
  defecto (ver el apartado de uBlock más abajo).
- **Bienvenida al primer arranque**: navegador predeterminado,
  personalización (tema, acento, buscador) y estado de uBlock.
- Pestañas que se duermen hasta que entras en ellas, restaurar sesión,
  reabrir pestaña cerrada, incógnito, marcadores con barra, historial,
  descargas, buscar en página, zoom, imprimir y pantalla completa.
- Buscador a elegir: DuckDuckGo, Brave, Google, Bing o Startpage.
- Datos 100 % locales en `%APPDATA%\LogitBrowser`: configuración,
  historial, marcadores y perfil. Nada sale del equipo.

## uBlock: qué viene incluido

- **uBlock Origin Lite** (Manifest V3, de Raymond Hill) viene incluido y
  activado por defecto: es el que bloquea anuncios y rastreadores.
  Se descarga durante la compilación desde su repositorio oficial
  (`uBlockOrigin/uBOL-home`), con versión fijada y SHA-256 verificado.
- El código de **uBlock Origin original 1.78.0** (Manifest V2) se conserva
  en [`extensions/uBlockOrigin/`](extensions/uBlockOrigin/) con su licencia
  GPLv3, pero no se incluye en la compilación: Chromium actual ya no
  ejecuta extensiones MV2.
- uBlock se puede apagar en Ajustes o desde la página de Extensiones.

## Tamaño

Al llevar su propio Chromium dentro, el instalador ronda los
**90–130 MB** y consume más RAM que un navegador basado en WebView2.
A cambio no depende de Microsoft Edge y las extensiones funcionan como
en Chrome. Para adelgazarlo se usa la distribución **minimal** de
CEF 158, solo idiomas español e inglés, ejecutable optimizado a tamaño
(`opt-level=z`, LTO, strip) e instalador NSIS con compresión LZMA sólida.

## Descargar

Descarga **`LogitBrowser-Instalador.exe`** desde la
[última release](https://github.com/DAVZ1337/LogitBrowser/releases/latest)
y ejecútalo: asistente en español, accesos directos en escritorio y
menú Inicio, y opción de abrir el navegador al terminar. La compilación
se hace con GitHub Actions y el instalador se verifica en el propio
runner (instalación silenciosa y arranque) antes de publicar.

El instalador no está firmado, así que Windows SmartScreen puede avisar:
«Más información» → «Ejecutar de todas formas». Se instala solo para el
usuario actual, sin permisos de administrador.

## Compilar desde el código

Requisitos: Windows x64 y Rust estable (MSVC).

```powershell
cargo build --release
```

El script de compilación del crate `cef` descarga CEF 158 (distribución
minimal) automáticamente. El ejecutable necesita el runtime de CEF junto
a él (`libcef.dll`, archivos `.pak`, locales…); el workflow de Actions
ya lo empaqueta todo y crea el instalador con NSIS.

## Privacidad

- Sin cuentas, sin sincronización en la nube y sin telemetría.
- Historial, marcadores, descargas y configuración viven en
  `%APPDATA%\LogitBrowser` y no se envían a ningún servidor.
- El modo incógnito usa un contexto en memoria que se borra al cerrar.

## Estado del proyecto

Proyecto personal en desarrollo activo. La versión 2.0 estrena el motor
CEF 158 con extensiones; puede haber fallos en funciones concretas
(extensiones, descargas, bienvenida). Los informes de errores son
bienvenidos en la pestaña **Issues**.

## Créditos y licencias

- [CEF](https://bitbucket.org/chromiumembedded/cef) y Chromium, con sus
  respectivas licencias.
- [uBlock Origin](https://github.com/gorhill/uBlock) y
  [uBlock Origin Lite](https://github.com/uBlockOrigin/uBOL-home), de
  Raymond Hill, licencia GPLv3 (ver `extensions/uBlockOrigin/LICENSE.txt`).
- Crate Rust [`cef`](https://crates.io/crates/cef).
- Diseño de la interfaz inspirado en navegadores minimalistas como
  [Helium](https://github.com/imputnet/helium) (GPL-3.0); no se copia
  código ni recursos de Helium: la interfaz, el acento y los iconos
  son propios de Logit Browser.
