# Omowser

Navegador web ultraligero para Windows construido en Rust con `tao` (ventana nativa) y `wry` (WebView2). No usa Tauri, Electron ni frameworks web para la interfaz: la UI nativa es mínima y el contenido se muestra con el runtime de WebView2 que ya trae Windows.

## Descarga e instalación

La distribución oficial es un único instalador por versión: `Omowser-Setup-<versión>.exe`, publicado en GitHub Releases (`https://github.com/elpedrito95/Omowser/releases` cuando el repositorio esté público). No se publica ZIP portable oficial; el ejecutable compilado localmente sigue funcionando en modo portable.

- Se instala por usuario, sin permisos de administrador, en `%LOCALAPPDATA%\Programs\Omowser`.
- Crea el acceso directo «Omowser» en el menú Inicio, lo registra en el buscador de aplicaciones de Windows y permite abrirlo con `Win+R` → `omowser` (mediante `App Paths`).
- El acceso directo al escritorio es opcional y está desmarcado por defecto.
- Usa el identificador de aplicación `elpedrito95.Omowser` (el mismo del acceso directo y de la ventana) y el icono propio de Omowser en ejecutable, instalador, accesos directos, ventana, barra de tareas y Aplicaciones instaladas.
- Al finalizar, la casilla `Ejecutar Omowser` está marcada por defecto y se puede desmarcar; no se configura ningún autoarranque con Windows.
- No se registra como navegador predeterminado ni asocia `http`, `https` o tipos de archivo, y no abre URLs recibidas por argumento.
- Si falta Microsoft Edge WebView2 Runtime, el instalador muestra un aviso en español con el enlace oficial de descarga y no continúa; no lo descarga ni lo empaqueta.

El instalador no está firmado con un certificado de código. Es esperable que SmartScreen muestre el aviso «Windows protegió tu PC»: pulsa «Más información» y luego «Ejecutar de todas formas». Una versión futura podrá añadir firma Authenticode sin cambiar el diseño.

Actualización y reinstalación:

- Las actualizaciones son manuales: se ejecuta el instalador de la versión nueva encima de la anterior y se conservan los datos.
- Si Omowser está abierto, el instalador lo cierra antes de reemplazar el ejecutable y no lo vuelve a abrir automáticamente.
- El `AppId` es fijo, por lo que reinstalar no duplica la entrada en Aplicaciones instaladas.

Desinstalación desde Configuración:

- Elimina siempre el programa, la marca de instalación, los accesos directos, la entrada `App Paths`, la entrada de Aplicaciones instaladas y la carpeta `%LOCALAPPDATA%\Programs\Omowser` sin residuos.
- Pregunta si se quieren borrar también los datos de `%LOCALAPPDATA%\Omowser` (incluido el perfil de WebView2). La opción por defecto es **No** (conservar los datos para una reinstalación posterior). Si se responde **Sí**, se borra la carpeta completa.

Limitación conocida del Administrador de tareas: `omowser.exe` aparece como Omowser con su icono, pero los procesos `msedgewebview2.exe` siguen apareciendo aparte como «Administrador de WebView2». No se usa MSIX ni `--single-process`; unificar esos procesos no es un objetivo de esta versión.

## Requisitos

- Windows 10 u 11 (64 bits).
- Microsoft Edge WebView2 Runtime (preinstalado en Windows 11 y en la mayoría de Windows 10 actualizados).
- Para compilar: Rust estable con el toolchain MSVC (`rustup default stable-msvc`) y el `rc.exe` del Windows SDK (lo usa `winresource` para incrustar icono, manifiesto y versión).
- Para generar el instalador: Inno Setup 6 (por ejemplo `winget install --id JRSoftware.InnoSetup` o el instalador oficial de `https://jrsoftware.org/isdl.php`). No hace falta para compilar ni ejecutar Omowser.

## Compilar y ejecutar

```powershell
cargo run --release
```

Comprobaciones de calidad:

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Generar el instalador en local (requiere Inno Setup 6 instalado):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1
```

El script lee la versión una sola vez de `Cargo.toml` (vía `cargo metadata`), ejecuta `cargo build --release`, localiza `ISCC.exe`, compila `installer\omowser.iss` con `/DAppVersion=<versión>` y genera `dist\Omowser-Setup-<versión>.exe`; al terminar comprueba el archivo, muestra su tamaño y calcula su SHA-256. La versión no se repite a mano en el `.iss`: el ejecutable, sus recursos Windows y el instalador toman la versión de `Cargo.toml`.

## Atajos

| Atajo | Acción |
|---|---|
| `Ctrl+T` | Nueva pestaña |
| `Ctrl+W` | Cerrar pestaña activa (al cerrar la última se cierra la app) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Siguiente / anterior pestaña |
| `Ctrl+L` | Abrir overlay de URL o búsqueda (en la página de inicio ya está abierto y enfocado) |
| `Enter` (en overlay) | Navegar a la URL o buscar en el buscador por defecto (DuckDuckGo Lite) |
| `Escape` (en overlay) | Cerrar overlay |
| `Ctrl+L` y escribir `:b` | Listar marcadores (↑/↓, `Enter` para abrir, `Escape` vuelve al buscador, o clic) |
| `→` (en la lista de marcadores) | Abrir el menú del marcador seleccionado (`Eliminar bookmark` / `Fijar bookmark` o `Desfijar bookmark`) |
| `↑`/`↓`, `Enter`, `←`/`Escape` (en el menú) | Elegir una opción, ejecutarla o volver a la lista |
| `Ctrl+D` | Guardar o actualizar la página actual en marcadores (muestra un aviso de 2 s) |
| `Alt+Left` / `Alt+Right` | Atrás / adelante |
| `Ctrl+R` | Recargar |
| `F1` | Abrir o cerrar la ayuda de atajos de teclado |

Los atajos funcionan también cuando el foco está dentro de un iframe: el iframe los reenvía al frame principal.

Reglas de navegación del overlay:

- Si el texto empieza con `http://` o `https://`, navega tal cual.
- `localhost`, `127.x.x.x`, `0.0.0.0` y `[::1]` (con puerto y/o ruta opcionales) se abren por `http://`.
- Si no contiene espacios y tiene un punto (p. ej. `github.com` o `example.com/ruta`), antepone `https://`.
- En cualquier otro caso busca en el buscador por defecto (DuckDuckGo Lite de fábrica).

En la lista de marcadores, `→` abre un menú sobre la entrada seleccionada. `Eliminar bookmark` pide confirmación (`Cancelar` queda seleccionado por defecto); `Fijar bookmark` mueve el marcador al principio de la lista y, si ya estaba fijado, la opción pasa a ser `Desfijar bookmark`. Se pueden fijar varios marcadores: todos aparecen primero y el último fijado queda arriba. Al desfijar, el marcador pasa al comienzo de los no fijados.

## Ayuda de atajos (`F1`)

`F1` abre o cierra un cartel con todos los atajos agrupados en cinco secciones: Navegación, Pestañas, Marcadores, Inicio y buscador, y Ayuda. Se inyecta en la pestaña activa (shadow root cerrado), centrado y sin ocupar toda la pantalla, con el fondo atenuado y desenfocado. La tarjeta usa tres columnas en ventanas normales (dos o una en ventanas angostas) y un diseño compacto para que todo entre sin scroll en el tamaño habitual.

- Se cierra con la `X`, con clic en el fondo, con `Escape`, con `F1` de nuevo (mantener `F1` apretado no alterna en bucle) o con cualquier otro atajo de navegador (`Ctrl+L`, `Ctrl+D`, `Ctrl+R`, `Alt+←/→`, `Ctrl+T`, `Ctrl+W`, `Ctrl+Tab`, `Ctrl+Shift+Tab`): primero se cierra la ayuda y luego se ejecuta la acción.
- Mientras está abierta bloquea el teclado y la rueda sobre el fondo, atrapa `Tab` en la `X` y conserva el estado del overlay `Ctrl+L`, de la lista de marcadores y del menú que estén debajo; al cerrarla se devuelve el foco correspondiente.
- En iframes `F1` se reenvía al frame principal, que abre la ayuda.

En la página de inicio, abajo al centro se muestra la pista `F1 · Atajos de teclado`, inyectada por Omowser en un shadow root cerrado: no modifica `home.html` y aparece también en archivos existentes o personalizados. No bloquea clics ni la selección, se adapta a tema claro/oscuro y queda desenfocada cuando la ayuda está abierta; no aparece en webs `http(s)` ni en iframes.

## Página de inicio y buscador

Cada pestaña nueva abre una página de inicio local (`file://`) mínima: sin red y sin recursos externos. Su barra de búsqueda es la misma del overlay de `Ctrl+L`, abierta y enfocada automáticamente al cargar el inicio: acepta las mismas reglas de URL/búsqueda y también `:b` para abrir los marcadores directamente al escribir. Debajo queda el selector `Buscador:`. La página de inicio no muestra marcadores por sí sola. La barra queda fijada en el inicio: al cambiar de pestaña y volver sigue visible, y `Escape` o un clic fuera solo le quitan el foco (y cierran la lista si estaba abierta), sin ocultarla. Los cambios en `home.html` se ven con `Ctrl+R` o al abrir una pestaña nueva; si se borra el archivo, se regenera la plantilla por defecto en la próxima pestaña nueva (sin IPC queda el formulario GET de respaldo a DuckDuckGo Lite).

Resolución de `home.html`:

1. En modo instalado (`installed.marker` junto al ejecutable), se usa siempre `home.html` dentro de `%LOCALAPPDATA%\Omowser`; no se consulta la carpeta del ejecutable.
2. En modo portable, si existe `home.html` junto al ejecutable, se usa ese.
3. Si no, se usa `home.html` en la carpeta de datos activa (ver abajo).
4. Si no existe ninguno, se escribe la plantilla embebida en la carpeta de datos activa y se carga esa copia editable.

El selector de la página de inicio cambia el buscador por defecto para el inicio y para el overlay `Ctrl+L`, en todas las pestañas abiertas, y lo guarda en `config.txt` como `search_engine=<id>`. Buscadores admitidos:

| id | Nombre | Plantilla |
|---|---|---|
| `duckduckgo-lite` | DuckDuckGo Lite | `https://lite.duckduckgo.com/lite/?q=` |
| `brave` | Brave Search | `https://search.brave.com/search?q=` |
| `google` | Google | `https://www.google.com/search?q=` |
| `startpage` | Startpage | `https://www.startpage.com/sp/search?query=` |
| `mojeek` | Mojeek | `https://www.mojeek.com/search?q=` |

Si `config.txt` no existe, no tiene `search_engine` o el valor es desconocido, se usa `duckduckgo-lite`. El archivo solo se reescribe al cambiar el buscador; se conservan comentarios y demás claves. En el inicio, `Tab` lleva el foco al selector y `↑`/`↓` recorren los buscadores en ciclo sin salir de él; los cambios rápidos se aplican en orden.

## Pestañas e hibernación

El WebView de cada pestaña se crea recién cuando se activa (lazy loading). Las pestañas en segundo plano que superan el timeout de inactividad se hibernan: se destruye su WebView y se conservan URL y título en memoria; al reactivarlas se recrea el WebView y se recarga la URL.

- El timeout por defecto es de 300 segundos.
- Las pestañas que están reproduciendo audio no se hibernan al vencer el timeout; se renueva su temporizador (snooze) y se vuelven a evaluar más tarde.
- Se puede configurar con `config.txt` (ver abajo).

## Archivos de datos y configuración

Omowser tiene dos modos de rutas:

- **Modo instalado:** cuando existe `installed.marker` junto a `omowser.exe` (lo instala el instalador en `%LOCALAPPDATA%\Programs\Omowser`), todos los datos —`bookmarks.txt`, `config.txt`, `blocklist.txt`, `home.html` y el perfil `WebView2`— se leen y escriben **solo** en `%LOCALAPPDATA%\Omowser`. No se consultan archivos ni perfiles junto al ejecutable (tampoco el perfil legado `omowser.exe.WebView2`), y no se hace la prueba de escritura en la carpeta del programa.
- **Modo portable:** sin la marca de instalación (por ejemplo `target\release\omowser.exe`), si la carpeta del ejecutable permite escribir todos los datos quedan junto a `omowser.exe`. Si es de solo lectura, los datos se guardan en `%LOCALAPPDATA%\Omowser` (salvo los archivos que ya existan junto al ejecutable, que conservan su prioridad en modo portable).

Migración manual desde 1.3.0 al modo instalado (no hay migración automática): con Omowser cerrado, copia `bookmarks.txt`, `config.txt`, `blocklist.txt` y `home.html` desde la carpeta del ejecutable anterior (por ejemplo `target\release`) a `%LOCALAPPDATA%\Omowser`. El perfil de WebView2 no hace falta copiarlo porque se regenera.

Reglas por archivo:

- **`bookmarks.txt`**: se guarda en la carpeta de datos activa (instalado, portable o fallback). Formato de una línea por marcador; los fijados llevan `# omowser:pinned` en la línea anterior:
  ```
  https://example.com/ | Título de la página
  # omowser:pinned
  https://fijado.example/ | Otro título
  ```
  Se ignoran líneas vacías y comentarios `#`, salvo `# omowser:pinned`, que marca el siguiente marcador como fijado. Al cargar, los fijados aparecen primero conservando su orden relativo; los archivos anteriores sin la marca se cargan como no fijados. La escritura es atómica y recuperable: se escribe `bookmarks.txt.tmp` con `sync_all`, se renombra el principal a `bookmarks.txt.bak`, se renombra el temporal al principal y se borra el backup. Si al iniciar falta el principal, se recupera `bookmarks.txt.bak`. Las URLs deben ser `http://` o `https://` con host no vacío y sin `|`; el deduplicado compara esquema y autoridad en minúsculas conservando ruta, query y fragment.
- **`blocklist.txt`**: en modo portable se busca primero junto al ejecutable y luego en la carpeta de datos; en modo instalado solo en la carpeta de datos. Un dominio por línea; se ignoran líneas vacías y comentarios `#`; admite prefijos `*.`, `.`, `||` y `http(s)://`. Bloquea el dominio y sus subdominios (respuesta HTTP 403 antes de descargar). Si el archivo no existe o está vacío no se instala el interceptor. Al abrir una pestaña nueva se comprueba si cambió el archivo y se recarga; las pestañas existentes conservan su lista hasta que su WebView se recree (hibernación o reapertura).
- **`home.html`**: página de inicio local. Resolución según el modo indicado arriba; si no existe se escribe la plantilla embebida. Es editable y se puede borrar para regenerarla.
- **`config.txt`**: en modo portable se busca primero junto al ejecutable y luego en la carpeta de datos; en modo instalado solo en la carpeta de datos. Formato `clave=valor`:
  ```
  hibernation_secs=300
  search_engine=duckduckgo-lite
  ```
  Si `hibernation_secs` falta, es inválido o es 0, se usa el valor por defecto de 300 segundos. Si `search_engine` falta o no está en la lista de buscadores admitidos, se usa `duckduckgo-lite`.
- **Perfil de WebView2**: en modo instalado va siempre en `%LOCALAPPDATA%\Omowser\WebView2`. En modo portable se guarda en `WebView2` dentro de la carpeta de datos activa, salvo que ya exista un perfil portable junto al ejecutable (incluido el nombre legado `omowser.exe.WebView2`), que se sigue usando.

## Seguridad y robustez

- El IPC nativo que recibe atajos, acciones de marcadores y configuración del buscador valida el `id` de la pestaña y la URL del documento remitente (`source`): solo se aceptan mensajes de la pestaña activa y de su documento principal, no de iframes ni de URLs arbitrarias. El cambio de buscador solo se acepta desde la página de inicio local (`home.html`). Las acciones de eliminar/fijar resuelven el marcador por URL canónica en el almacenamiento nativo, sin confiar en índices ni títulos enviados por la página.
- El overlay, los avisos, la ayuda `F1` y la pista del inicio usan shadow DOM cerrado y estilos mediante `CSSStyleSheet`/`adoptedStyleSheets` con fallback a `<style>`, para funcionar en sitios con CSP estricta. La ayuda y la pista son DOM local al script inyectado: no agregan procesos, WebViews, mensajes IPC ni funciones globales nuevas.
- `[profile.release]` usa optimización por tamaño (`opt-level = "z"`, `lto = true`, `strip = true`, `panic = "abort"`, `codegen-units = 1`).
- El ejecutable incrusta icono, manifiesto (`asInvoker` y `supportedOS` de Windows 10/11, sin declarar DPI awareness) y `VERSIONINFO` con `winresource` solo en compilación; el icono de ventana y barra de tareas usa el recurso ya incrustado (`IconExtWindows::from_resource(1, None)`), sin buffers RGBA extra en el binario.
- Identidad de aplicación: AUMID `elpedrito95.Omowser` fijado con `SetCurrentProcessExplicitAppUserModelID` antes de crear la ventana, el mismo que usan los accesos directos; si Windows devuelve error, la app arranca igualmente.

## Estructura del proyecto

- `src/main.rs`: bucle de eventos, cierre, resize, foco, temporizador de hibernación y fijado del AUMID.
- `src/window.rs`: ventana nativa centrada al 80 % de la pantalla con icono desde el recurso embebido.
- `src/tabs.rs`: pestañas, `WebContext` compartido, IPC validado, overlay, avisos, ayuda `F1`, pista del inicio, hibernación y bloqueo.
- `src/blocker.rs`: carga y recarga de `blocklist.txt` e intercepción WebView2.
- `src/storage.rs`: modos instalado/portable, resolución pura de rutas de datos y perfil, persistencia atómica y marcadores.
- `src/config.rs`: `Config`, buscadores admitidos (`SearchEngine`) y lectura/escritura de `config.txt`.
- `src/home.rs` y `assets/home.html`: resolución, URL y plantilla embebida de la página de inicio local.
- `assets/omowser.ico` y `assets/omowser.manifest`: icono multi-resolución y manifiesto de Windows.
- `build.rs`: recursos Windows con `winresource` (icono, manifiesto y versión derivada de `Cargo.toml`).
- `installer/omowser.iss` e `installer/installed.marker`: script de Inno Setup 6 y marca de modo instalado.
- `scripts/build-installer.ps1`: compilación local del instalador y cálculo del SHA-256.
- `.github/workflows/ci.yml`: CI de formato, clippy, tests y build release.
- `.github/workflows/release.yml`: workflow de release (instalador, artefacto y borrador en GitHub Releases).

## CI y workflow de release

`.github/workflows/ci.yml` (`windows-latest`) ejecuta en cada push y pull request `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `cargo build --release`; no necesita Inno Setup.

`.github/workflows/release.yml`:

- Se dispara con el push de un tag `v*` o manualmente con `workflow_dispatch`. Tiene permisos de solo lectura a nivel general y `contents: write` únicamente en el job de publicación.
- En el job de compilación (`windows-latest`) deriva la versión de `Cargo.toml` una sola vez; si es un tag, comprueba que sea exactamente `v<versión>` y falla con un mensaje claro si no coincide. Ejecuta `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` y `scripts/build-installer.ps1`.
- Usa el Inno Setup preinstalado en el runner y, solo si `ISCC.exe` no estuviera disponible, lo instala como respaldo con Chocolatey.
- Sube como artefacto el instalador `Omowser-Setup-<versión>.exe` y su archivo `.sha256` con las acciones oficiales de GitHub (`checkout`, `rust-toolchain`, `upload-artifact`/`download-artifact`), sin acciones de terceros y sin subir ZIP portables ni `target/`/`dist/` completos.
- En push de tags, el job de publicación descarga el artefacto y crea un release **en borrador** con `gh release create` (`--draft`), cuyo cuerpo incluye el SHA-256, los requisitos de WebView2 y el aviso de SmartScreen. El release queda pendiente de revisión y publicación manual en GitHub.
- `workflow_dispatch` sirve para probar la compilación del instalador y descargar el artefacto sin crear ningún release.
