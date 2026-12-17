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
| `Ctrl+L` | Abrir overlay de URL o búsqueda |
| `Enter` (en overlay) | Navegar a la URL o buscar en DuckDuckGo |
| `Escape` (en overlay) | Cerrar overlay |
| `Ctrl+L` y escribir `:b` | Listar marcadores (flechas, `Enter` para abrir, `Escape` para cerrar o clic) |
| `Ctrl+D` | Guardar o actualizar la página actual en marcadores (muestra un aviso de 2 s) |
| `Alt+Left` / `Alt+Right` | Atrás / adelante |
| `Ctrl+R` | Recargar |

Los atajos funcionan también cuando el foco está dentro de un iframe: el iframe los reenvía al frame principal.

Reglas de navegación del overlay:

- Si el texto empieza con `http://` o `https://`, navega tal cual.
- `localhost`, `127.x.x.x`, `0.0.0.0` y `[::1]` (con puerto y/o ruta opcionales) se abren por `http://`.
- Si no contiene espacios y tiene un punto (p. ej. `github.com` o `example.com/ruta`), antepone `https://`.
- En cualquier otro caso busca en DuckDuckGo.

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

- **`bookmarks.txt`**: se guarda en la carpeta de datos activa (portable o fallback). Formato de una línea por marcador:
  ```
  https://example.com/ | Título de la página
  ```
  Se ignoran líneas vacías y las que empiezan con `#`. La escritura es atómica y recuperable: se escribe `bookmarks.txt.tmp` con `sync_all`, se renombra el principal a `bookmarks.txt.bak`, se renombra el temporal al principal y se borra el backup. Si al iniciar falta el principal, se recupera `bookmarks.txt.bak`. Las URLs deben ser `http://` o `https://` con host no vacío y sin `|`; el deduplicado compara esquema y autoridad en minúsculas conservando ruta, query y fragment.
- **`blocklist.txt`**: se busca primero junto al ejecutable (modo portable) y luego en la carpeta de datos. Un dominio por línea; se ignoran líneas vacías y comentarios `#`; admite prefijos `*.`, `.`, `||` y `http(s)://`. Bloquea el dominio y sus subdominios (respuesta HTTP 403 antes de descargar). Si el archivo no existe o está vacío no se instala el interceptor. Al abrir una pestaña nueva se comprueba si cambió el archivo y se recarga; las pestañas existentes conservan su lista hasta que su WebView se recree (hibernación o reapertura).
- **`config.txt`**: se busca primero junto al ejecutable y luego en la carpeta de datos. Formato `clave=valor`; actualmente:
  ```
  hibernation_secs=300
  ```
  Si falta, el valor es inválido o es 0, se usa el valor por defecto de 300 segundos.
- **Perfil de WebView2**: se guarda en `WebView2` dentro de la carpeta de datos activa. Si ya existe un perfil portable junto al ejecutable (incluido el nombre legado `omowser.exe.WebView2`), se sigue usando ese perfil.

## Seguridad y robustez

- El IPC nativo que recibe atajos y marcadores valida el `id` de la pestaña y la URL del documento remitente (`source`): solo se aceptan mensajes de la pestaña activa y de su documento principal, no de iframes ni de URLs arbitrarias.
- El overlay y los avisos usan shadow DOM cerrado y estilos mediante `CSSStyleSheet`/`adoptedStyleSheets` con fallback a `<style>`, para funcionar en sitios con CSP estricta.
- `[profile.release]` usa optimización por tamaño (`opt-level = "z"`, `lto = true`, `strip = true`, `panic = "abort"`, `codegen-units = 1`).

## Estructura del proyecto

- `src/main.rs`: bucle de eventos, cierre, resize, foco y temporizador de hibernación.
- `src/window.rs`: ventana nativa centrada al 80 % de la pantalla.
- `src/tabs.rs`: pestañas, `WebContext` compartido, IPC validado, overlay, avisos, hibernación y bloqueo.
- `src/blocker.rs`: carga y recarga de `blocklist.txt` e intercepción WebView2.
- `src/storage.rs`: rutas de datos con fallback, persistencia atómica y marcadores.

## CI

El flujo de GitHub Actions (`.github/workflows/ci.yml`, `windows-latest`) ejecuta `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `cargo build --release`.
