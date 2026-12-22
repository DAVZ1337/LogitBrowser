# Logit Browser 2.0 — versión CEF

Navegador Windows en Rust con **CEF 158 en Chrome runtime**: la misma
interfaz oscura y minimalista estilo Helium, pero con Chromium de verdad
y **extensiones de Chrome** (menú ⋮ → Extensiones / Chrome Web Store, y
extensiones desempaquetadas en `%APPDATA%\LogitBrowser\extensiones`).

Al primer arranque sale la bienvenida: navegador predeterminado,
personalización (tema, acento, buscador) y uBlock activado.

## uBlock: cuál bloquea de verdad

- **uBlock Origin Lite** (MV3, de Raymond Hill) viene incluido y activado
  por defecto: es el que bloquea anuncios y rastreadores en Chromium 158.
  Se descarga en el build desde su GitHub oficial
  (`uBlockOrigin/uBOL-home`, versión fijada y SHA-256 verificado).
- **uBlock Origin original 1.78.0** (MV2) va desempaquetado en
  `extensions/uBlockOrigin/`, como pediste, y también se intenta cargar.
  Pero Chromium 158 ya no ejecuta extensiones MV2, así que probablemente
  aparecerá desactivado en `chrome://extensions` y no bloqueará. Por eso
  el activo de verdad es Lite.
- Puedes apagar uBlock en Ajustes (se aplica al reiniciar) o desactivar
  cada extensión en Extensiones.

## Tamaño, sin humo

CEF pesa. La versión WebView2 era 1,3 MB; esta, con Chromium dentro,
rondará los **100 MB o más** de instalador y gastará más RAM. Para que
pese lo menos posible: distribución **minimal** de CEF 158 (la que
descarga el crate `cef`), locales solo es/en, sin símbolos ni archivos
de test, exe con `opt-level=z` + LTO + strip y compresión sólida LZMA
máxima en NSIS. Se conservan `vk_swiftshader`, `vulkan-1` y
`d3dcompiler_47` porque quitarlos rompe WebGL/GPU en PCs sin GPU decente.

## Compilar en GitHub Actions (recomendado)

1. Crea un repositorio en tu GitHub y sube todo este código
   (sin la carpeta `target/`).
2. Ve a la pestaña **Actions** → «Compilar Logit Browser CEF (Windows)».
3. Pulsa **Run workflow** (también se ejecuta solo al hacer push a `main`).
4. Al terminar, descarga el artefacto **LOGIT-BROWSER-Windows-x64**:
   dentro va `LogitBrowser-Instalador.exe` y la carpeta `app/` con el
   ejecutable y el runtime de CEF.

No se publica ninguna Release automática; eso lo decides tú.

## Compilar en local (Windows)

```powershell
cargo build --release
```

El build script del crate `cef` descarga CEF 158 minimal él solo. El
ejecutable necesita el runtime de CEF junto a él (libcef.dll, .pak,
locales…): el workflow de Actions ya lo empaqueta todo y crea el
instalador con NSIS.

## Tus datos

Todo local, sin cuentas ni nube: config, historial, marcadores,
descargas y perfil en `%APPDATA%\LogitBrowser` (comparte config con la
versión WebView2; el perfil CEF va aparte en `perfil-cef`).

## Aviso honesto

Compilado y comprobado con `cargo check`, pero aún no probado en un
Windows real: la primera prueba en tu PC manda, sobre todo extensiones,
descargas y que no se duplique la barra de Chrome. El instalador no está
firmado, así que SmartScreen puede avisar («Más información» →
«Ejecutar de todas formas»).
