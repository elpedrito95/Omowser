# Omowser

Navegador web ultraligero para Windows construido en Rust con `tao` (ventana nativa) y `wry` (WebView2). No usa Tauri, Electron ni frameworks web para la interfaz: la UI nativa es mínima y el contenido se muestra con el runtime de WebView2 que ya trae Windows.

## Requisitos

- Windows 10 u 11 (64 bits).
- Microsoft Edge WebView2 Runtime (preinstalado en Windows 11 y en la mayoría de Windows 10 actualizados).
- Para compilar: Rust estable con el toolchain MSVC (`rustup default stable-msvc`).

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

1. Si existe `home.html` junto al ejecutable (modo portable), se usa ese.
2. Si no, se usa `home.html` en la carpeta de datos activa (ver abajo).
3. Si no existe ninguno, se escribe la plantilla embebida en la carpeta de datos activa y se carga esa copia editable.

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

Omowser funciona en modo portable cuando la carpeta del ejecutable permite escribir: todos los archivos de datos quedan junto a `omowser.exe`.

Si la carpeta del ejecutable es de solo lectura (p. ej. `Program Files`), los datos se guardan en:

```
%LOCALAPPDATA%\Omowser
```

Reglas por archivo:

- **`bookmarks.txt`**: se guarda en la carpeta de datos activa (portable o fallback). Formato de una línea por marcador; los fijados llevan `# omowser:pinned` en la línea anterior:
  ```
  https://example.com/ | Título de la página
  # omowser:pinned
  https://fijado.example/ | Otro título
  ```
  Se ignoran líneas vacías y comentarios `#`, salvo `# omowser:pinned`, que marca el siguiente marcador como fijado. Al cargar, los fijados aparecen primero conservando su orden relativo; los archivos anteriores sin la marca se cargan como no fijados. La escritura es atómica y recuperable: se escribe `bookmarks.txt.tmp` con `sync_all`, se renombra el principal a `bookmarks.txt.bak`, se renombra el temporal al principal y se borra el backup. Si al iniciar falta el principal, se recupera `bookmarks.txt.bak`. Las URLs deben ser `http://` o `https://` con host no vacío y sin `|`; el deduplicado compara esquema y autoridad en minúsculas conservando ruta, query y fragment.
- **`blocklist.txt`**: se busca primero junto al ejecutable (modo portable) y luego en la carpeta de datos. Un dominio por línea; se ignoran líneas vacías y comentarios `#`; admite prefijos `*.`, `.`, `||` y `http(s)://`. Bloquea el dominio y sus subdominios (respuesta HTTP 403 antes de descargar). Si el archivo no existe o está vacío no se instala el interceptor. Al abrir una pestaña nueva se comprueba si cambió el archivo y se recarga; las pestañas existentes conservan su lista hasta que su WebView se recree (hibernación o reapertura).
- **`home.html`**: página de inicio local. Se resuelve primero junto al ejecutable, luego en la carpeta de datos; si no existe se escribe la plantilla embebida. Es editable y se puede borrar para regenerarla.
- **`config.txt`**: se busca primero junto al ejecutable y luego en la carpeta de datos. Formato `clave=valor`:
  ```
  hibernation_secs=300
  search_engine=duckduckgo-lite
  ```
  Si `hibernation_secs` falta, es inválido o es 0, se usa el valor por defecto de 300 segundos. Si `search_engine` falta o no está en la lista de buscadores admitidos, se usa `duckduckgo-lite`.
- **Perfil de WebView2**: se guarda en `WebView2` dentro de la carpeta de datos activa. Si ya existe un perfil portable junto al ejecutable (incluido el nombre legado `omowser.exe.WebView2`), se sigue usando ese perfil.

## Seguridad y robustez

- El IPC nativo que recibe atajos, acciones de marcadores y configuración del buscador valida el `id` de la pestaña y la URL del documento remitente (`source`): solo se aceptan mensajes de la pestaña activa y de su documento principal, no de iframes ni de URLs arbitrarias. El cambio de buscador solo se acepta desde la página de inicio local (`home.html`). Las acciones de eliminar/fijar resuelven el marcador por URL canónica en el almacenamiento nativo, sin confiar en índices ni títulos enviados por la página.
- El overlay, los avisos, la ayuda `F1` y la pista del inicio usan shadow DOM cerrado y estilos mediante `CSSStyleSheet`/`adoptedStyleSheets` con fallback a `<style>`, para funcionar en sitios con CSP estricta. La ayuda y la pista son DOM local al script inyectado: no agregan procesos, WebViews, mensajes IPC ni funciones globales nuevas.
- `[profile.release]` usa optimización por tamaño (`opt-level = "z"`, `lto = true`, `strip = true`, `panic = "abort"`, `codegen-units = 1`).

## Estructura del proyecto

- `src/main.rs`: bucle de eventos, cierre, resize, foco y temporizador de hibernación.
- `src/window.rs`: ventana nativa centrada al 80 % de la pantalla.
- `src/tabs.rs`: pestañas, `WebContext` compartido, IPC validado, overlay, avisos, ayuda `F1`, pista del inicio, hibernación y bloqueo.
- `src/blocker.rs`: carga y recarga de `blocklist.txt` e intercepción WebView2.
- `src/storage.rs`: rutas de datos con fallback, persistencia atómica y marcadores.
- `src/config.rs`: `Config`, buscadores admitidos (`SearchEngine`) y lectura/escritura de `config.txt`.
- `src/home.rs` y `assets/home.html`: resolución, URL y plantilla embebida de la página de inicio local.

## CI

El flujo de GitHub Actions (`.github/workflows/ci.yml`, `windows-latest`) ejecuta `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `cargo build --release`.
