# PLAN.md — Hoja de ruta

> Las secciones de Etapas 1–7 se conservan como histórico. Desde la versión `1.1.0` el trabajo se identifica únicamente por número de versión.

## Etapa 1 — Ventana mínima (`v0.1-etapa1`)
- Inicializar proyecto Rust con `cargo init`.
- Configurar `Cargo.toml` con `tao` y `wry`.
- Abrir ventana nativa sin menú que ocupe el 80 % de la pantalla cargando `https://duckduckgo.com`.
- Crear `.gitignore`, inicializar git y crear repo privado `nano-browser` con `gh repo create --private`.
- Commit y tag `v0.1-etapa1`.

## Etapa 2 — Control por teclado y barra URL (`v0.2-etapa2`)
- Refactorizar en `src/main.rs` y `src/window.rs`.
- Atajos:
  - `Ctrl+L`: overlay minimalista para URL o búsqueda en DuckDuckGo; se oculta con `Enter` o `Escape`.
  - `Alt+Left`: atrás.
  - `Alt+Right`: adelante.
  - `Ctrl+R`: recargar.
- Tag `v0.2-etapa2`.

## Etapa 3 — Multi-pestaña con Lazy Loading (`v0.3-etapa3`)
- Crear `src/tabs.rs` usando un único `WebContext` compartido de `wry` para todas las pestañas.
- Atajos:
  - `Ctrl+T`: nueva pestaña.
  - `Ctrl+W`: cerrar pestaña.
  - `Ctrl+Tab`: siguiente pestaña.
- Mostrar `[índice/total] Título` en la barra de título nativa de Windows.
- Solo la pestaña activa debe tener el WebView visible.
- Tag `v0.3-etapa3`.

## Etapa 4 — Hibernación automática (`v0.4-etapa4`)
- En `src/tabs.rs`, registrar el último instante de uso de cada pestaña.
- Si una pestaña en segundo plano supera 5 minutos de inactividad: destruir su `WebView` conservando solo URL y título en memoria.
- Al volver a seleccionarla: recrear el `WebView` y cargar la URL automáticamente.
- Tag `v0.4-etapa4`.

## Etapa 5 — Bloqueador en red (`v0.5-etapa5`)
- Crear `src/blocker.rs`.
- Al iniciar, leer `blocklist.txt` (un dominio por línea) desde la carpeta del ejecutable hacia un `HashSet<String>`.
- Interceptar peticiones en WebView2 y cancelar cualquier dominio de la lista antes de descargar recursos.
- Tag `v0.5-etapa5`.

## Etapa 6 — Persistencia y optimización final (`v0.6-etapa6`)
- Crear `src/storage.rs` para guardar marcadores en `bookmarks.txt` con `Ctrl+D` (`URL | Título`).
- Abrir marcadores desde `Ctrl+L` escribiendo `:b`.
- Configurar `[profile.release]` en `Cargo.toml`:
  - `opt-level = "z"`
  - `lto = true`
  - `strip = true`
- Tag `v0.6-etapa6`.

## Etapa 7 — Cierre de v1: robustez, optimizaciones y documentación (`v0.7-etapa7`)

- **Origen:** auditoría de cierre de v1 sobre el commit `5e7a355` (2026-12-16). Estado verificado: build debug/release OK, 7/7 tests OK, árbol limpio; pendientes: formato rustfmt y 5 lints de clippy.
- **Reglas:** respetar `AGENTS.md` (una etapa por vez, sin dependencias nuevas salvo necesidad justificada, sin commit/tag/push hasta que el usuario pruebe personalmente cada funcionalidad). Al cerrar: actualizar `STATUS.md` y `docs/consumo-recursos.md`, commit, tag y push.
- **Nota:** las líneas citadas corresponden al commit de origen; pueden moverse durante la implementación.

### P1 — Obligatorio (bloquea el cierre de v1)

#### 7.1 Validar el IPC nativo (`src/tabs.rs`)
- **Problema:** `window.ipc` existe en todos los frames (wry inyecta el puente en cada documento) y el handler actual no valida nada: cualquier página o iframe puede enviar `new-tab`, `close-tab`, `bookmark\n<url>\n<título>` o `bookmarks`. Ejemplo: un iframe de anuncios puede abrir pestañas en bucle, o una página puede escribir marcadores arbitrarios.
- **Tareas:**
  - [ ] Incluir el `id` de la pestaña que originó el mensaje en los eventos: `Event::Shortcut { id, shortcut }` (hoy es `Shortcut(Shortcut)`), y `source: String` con `request.uri()` en `Bookmark`/`Bookmarks`.
  - [ ] En `Browser::handle`, localizar la pestaña por `id`; si no existe, ignorar.
  - [ ] Aceptar atajos solo si `id` es la pestaña activa **y** `source` coincide con la URL del documento de esa pestaña (`webview.url()`).
  - [ ] Aceptar `bookmark` solo si además la URL enviada coincide con `source` (se guarda la página actual, no una arbitraria).
  - [ ] Aceptar `bookmarks` (`:b`) solo desde la pestaña activa y con `source` válido.
  - [ ] Opcional: límite simple anti-spam (p. ej. ignorar `new-tab` si llegó otro hace < 200 ms).
  - [ ] Extraer un helper puro (`fn same_document(source: &str, current: &str) -> bool`) y agregar `#[cfg(test)] mod tests` con casos: URL igual acepta, URL de iframe rechaza, URL distinta rechaza, `about:blank` rechaza.
- **Aceptación:** los atajos siguen funcionando en la página principal y en iframes (el iframe los reenvía por `postMessage` y el IPC sale del frame principal); un iframe o página que llame `window.ipc.postMessage` directamente no logra abrir/cerrar pestañas ni falsear marcadores.

#### 7.2 Persistencia de marcadores robusta (`src/storage.rs`, script en `src/tabs.rs`)
- **Problema:** `fs::write` no es atómico (un corte trunca `bookmarks.txt`); los errores solo van a `eprintln!` (invisible en la app windows); `normalize_url` acepta `http://` sin host, el dedupe distingue mayúsculas y una URL con `|` rompe el formato `URL | Título`.
- **Tareas:**
  - [ ] Escritura recuperable: escribir `bookmarks.txt.tmp` y `sync_all`; si existe el principal, renombrarlo a `bookmarks.txt.bak`; renombrar el tmp al principal; borrar el bak. Al cargar: usar el principal y, si falta, recuperar el bak (restaurarlo); borrar tmp obsoletos.
  - [ ] Validar URL: exigir host no vacío después de `http(s)://`, rechazar `|` además de espacios/controles.
  - [ ] Canonicalizar para dedupe: esquema y autoridad en minúsculas, ruta/query/fragment intactos (se puede guardar la URL original, pero comparar por la clave canónica).
  - [ ] Feedback de usuario: agregar `window.__omowserToast(texto)` al script inyectado (aviso chico, 2 s, en su propio shadow root para no depender de que el overlay esté abierto) y llamarlo desde `Event::Bookmark` con "Marcador guardado", "Marcador actualizado" o "No se pudo guardar el marcador".
  - [ ] Tests: URL con `|` rechazada; `http://` rechazada; `HTTPS://Example.com/a` y `https://example.com/a` deduplican; recuperación desde bak; roundtrip existente sigue verde.
- **Aceptación:** `Ctrl+D` siempre da feedback; matar el proceso a mitad de guardado no pierde la lista anterior; no se duplican entradas equivalentes.

#### 7.3 Limpieza estática (`src/*.rs`)
- **Problema:** `cargo fmt --check` falla (imports y wrapping) y `cargo clippy --all-targets -- -D warnings` reporta 5 lints: `enum_variant_names` en `Shortcut` (`src/tabs.rs:22`) y `collapsible_if` en `src/tabs.rs:127,139,222,263`.
- **Tareas:**
  - [ ] Pasar `cargo fmt`.
  - [ ] Resolver los lints (colapsar `if` con let-chains; para `Shortcut`, renombrar variantes o `#[allow(clippy::enum_variant_names)]` con comentario justificando el nombre de dominio).
- **Aceptación:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` y `cargo build --release` en verde.

### P2 — Robustez recomendada

#### 7.4 Overlay compatible con CSP (`src/tabs.rs`, script)
- **Problema:** el overlay inyecta un `<style>`; un CSP estricto (`style-src` sin `unsafe-inline`) puede bloquearlo y dejar el overlay sin estilos.
- **Tareas:** [ ] construir el CSS con `new CSSStyleSheet()` + `replaceSync` y asignarlo a `shadow.adoptedStyleSheets`; [ ] fallback al `<style>` actual si la API no existe.
- **Aceptación:** probar con un servidor local que envíe `Content-Security-Policy: default-src 'self'; style-src 'self'`: el overlay se ve y funciona igual.

#### 7.5 Hibernación consciente de audio y configurable (`src/tabs.rs`)
- **Problema:** se destruyen pestañas en segundo plano aunque estén reproduciendo audio/video; el timeout está fijo en 5 min.
- **Tareas:**
  - [ ] Consultar `ICoreWebView2_8::IsDocumentPlayingAudio` (cast de `webview.webview()`; verificar que `webview2-com` 0.39 exporte la interfaz; si el cast falla, mantener el comportamiento actual).
  - [ ] No hibernar pestañas audibles; en `hibernate_expired` renovar su `last_used` (snooze) para no crear un bucle con `WaitUntil` vencido (crítico: `next_hibernation` y `hibernate_expired` deben ser coherentes).
  - [ ] Leer el timeout de `config.txt` junto al ejecutable (`hibernation_secs=300`; default si falta o es inválido).
- **Aceptación:** una pestaña con audio en segundo plano sobrevive al timeout, se hiberna al pausar, y el bucle de eventos no queda girando en vacío.

#### 7.6 Rutas de datos con fallback (`src/tabs.rs`, `src/storage.rs`, `src/blocker.rs`)
- **Problema:** `bookmarks.txt`, `blocklist.txt` y el perfil WebView2 (`omowser.exe.WebView2`) viven junto al ejecutable; en una carpeta de solo lectura (Program Files) los marcadores fallan y WebView2 no arranca.
- **Tareas:**
  - [ ] Helper `data_dir()`: usar la carpeta del ejecutable si se puede crear un archivo de prueba (crear y borrar); si no, `%LOCALAPPDATA%\Omowser`.
  - [ ] Usarlo en `Storage`, en la lectura de `blocklist.txt` (buscar primero junto al ejecutable para mantener el modo portable y luego en el data dir) y en `WebContext::new(Some(dir.join("WebView2")))`.
  - [ ] Si ya existe el perfil junto al ejecutable, seguir usándolo (modo portable gana).
  - [ ] Documentar la ubicación en `README.md`/`STATUS.md`.
- **Aceptación:** desde una carpeta escribible todo queda junto al exe; desde una carpeta de solo lectura la app arranca, guarda marcadores y persiste el perfil en `%LOCALAPPDATA%\Omowser`.

#### 7.7 Recarga de blocklist (`src/blocker.rs`, `src/tabs.rs`)
- **Problema:** `blocklist.txt` se lee solo al iniciar.
- **Tareas (sin costo en el hot path):** [ ] al crear una pestaña nueva, comparar el mtime de `blocklist.txt` con el de la última carga; si cambió, `Browser.blocker = Arc::new(Blocker::load_from_exe_dir())`; [ ] las pestañas existentes conservan la lista anterior hasta que su WebView se recree (hibernación o reapertura) — documentarlo.
- **Aceptación:** editar `blocklist.txt`, abrir una pestaña nueva y verificar con el servidor local que el nuevo dominio se bloquea sin reiniciar.

### P3 — Mejoras menores

#### 7.8 Ajustes de bajo costo
- [ ] `Browser::resize`: ajustar bounds solo del WebView activo (los ocultos reciben bounds al activarse) (`src/tabs.rs`).
- [ ] `Storage::add_bookmark`: mutar en sitio en vez de clonar el vector completo; revertir si falla la escritura (`src/storage.rs`).
- [ ] `Blocker`: evitar la doble asignación por request (`host_from_url` devuelve `&str` y se pasa a minúsculas una sola vez) (`src/blocker.rs`).
- [ ] `Cargo.toml`: probar `panic = "abort"` y `codegen-units = 1` en release; medir tamaño y revertir si no mejora o rompe algo. Línea base: 676.864 bytes.

#### 7.9 Documentación y CI
- [ ] `README.md`: qué es Omowser, stack, requisitos (Windows 10/11 + WebView2), atajos, formatos de `blocklist.txt`/`bookmarks.txt`, ubicación de datos (portable/fallback), configuración de hibernación y cómo compilar.
- [ ] CI en GitHub Actions (`.github/workflows/ci.yml`, `windows-latest`): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release`.
- [ ] Al cerrar: actualizar `STATUS.md` y `docs/consumo-recursos.md` con las mediciones finales, commit, tag `v0.7-etapa7`, `git push && git push --tags`; opcionalmente tag `v1.0` una vez verificado.

### Orden sugerido
1. 7.1 y 7.2 (cambios de comportamiento) con tests.
2. 7.3 (fmt + clippy) para dejar la base limpia.
3. 7.4 a 7.7 (P2), probando cada una.
4. 7.8 y 7.9 (P3), medición final y cierre.

### Verificación manual del usuario (antes de commit/tag)
- [ ] `Ctrl+T/W/Tab` y `Ctrl+Shift+Tab` en la página principal y dentro de un iframe.
- [ ] `Ctrl+D` guarda con aviso, actualiza sin duplicar y persiste tras reiniciar.
- [ ] `Ctrl+L` + `:b`: flechas, `Enter`, `Escape`, clic.
- [ ] `Alt+Left/Right`, `Ctrl+R`, `Ctrl+L` con URL, búsqueda y `localhost`.
- [ ] Bloqueador con servidor local: recurso bloqueado 403, permitido intacto.
- [ ] Hibernación: pestaña con audio no se destruye; al pausar sí.
- [ ] Overlay en un sitio con CSP estricto.
- [ ] Modo portable y modo solo lectura (fallback a `%LOCALAPPDATA%`).
- [ ] Recarga de blocklist sin reiniciar.

## Versión 1.1.0 — Eliminar y fijar marcadores

- **Origen:** mejora solicitada por el usuario después del cierre formal de v1.0 (commit `3c88c0a`, tag `v1.0`). Esta versión se identifica únicamente por su número: **`1.1.0`**, con tag de cierre **`v1.1.0`**.
- **Estado:** planificada, sin implementar. No empezar hasta que el usuario lo confirme explícitamente.
- **Reglas:** respetar `AGENTS.md` (una versión por vez, sin dependencias nuevas ni frameworks web, sin commit/tag/push hasta que el usuario pruebe personalmente cada funcionalidad). Mantener CSP estricta, IPC validado y escritura atómica.

### Decisiones acordadas
- Se pueden fijar varios marcadores. Todos aparecen primero y, entre los fijados, el último fijado queda arriba.
- Sobre un marcador fijado, el menú ofrece `Desfijar bookmark` en lugar de `Fijar bookmark`.
- Eliminar un marcador siempre pide confirmación.

### Modelo y persistencia (`src/storage.rs`)
- [ ] Agregar `pinned: bool` a `Bookmark`. El orden del `Vec<Bookmark>` debe coincidir con el orden visible.
- [ ] Persistir el estado fijado en `bookmarks.txt` con una línea especial inmediatamente anterior al marcador:
  ```text
  https://ejemplo.com/ | Normal
  # omowser:pinned
  https://fijado.test/ | Fijado
  ```
  Las versiones anteriores ignoran el comentario y leen el marcador; los archivos existentes se cargan como no fijados. Los títulos con `|` siguen funcionando sin ambigüedad.
- [ ] Al cargar, aplicar la marca al siguiente marcador y dejar los fijados primero con orden relativo estable. El deduplicado mantiene la regla actual: la última aparición define título y estado fijado.
- [ ] Fijar: marcar `pinned = true` y mover el marcador a la posición 0. Desfijar: marcar `pinned = false` y moverlo a la primera posición de los no fijados. Ambas operaciones buscan por URL canónica.
- [ ] Eliminar: quitar el marcador buscado por URL canónica.
- [ ] Reutilizar la escritura atómica y recuperable existente; si falla, revertir el cambio en memoria. `Ctrl+D` sigue actualizando solo el título sin cambiar estado fijado ni orden.
- [ ] Incluir `pinned` en `to_json()`.
- [ ] Tests: carga de archivo v1 sin marcas; roundtrip con `# omowser:pinned`, títulos con `|` y recuperación desde `.bak`; fijar dos marcadores y comprobar que el último queda arriba; desfijar y comprobar la primera posición de los no fijados; eliminar existente/inexistente y URL inválida; `Ctrl+D` conserva el estado fijado; JSON con `pinned`.

### Acciones nativas e IPC (`src/tabs.rs`)
- [ ] Agregar un evento de acciones de marcador con dos operaciones: eliminar y establecer fijado (`true`/`false`).
- [ ] Mensajes del overlay:
  - `bookmark-delete\n<url>`
  - `bookmark-pin\n<url>\n<0|1>`
- [ ] Enviar el estado deseado (fijar/desfijar), no un toggle, para que repetir una acción no la invierta.
- [ ] Validar igual que `Bookmarks`: pestaña activa y documento principal coincidente (`active_document_matches`). Resolver el marcador por URL canónica en `Storage`; no confiar en índices ni títulos de la página.
- [ ] Responder en una sola llamada al script con la lista actualizada y ordenada, la URL que debe quedar seleccionada y el resultado/aviso. Para eliminar, seleccionar el marcador que ocupa ese índice o el anterior si se borró el último; para fijar/desfijar, seguir al mismo marcador.
- [ ] Avisos: `Marcador fijado`, `Marcador desfijado`, `Marcador eliminado` y sus equivalentes de error. Un fallo de persistencia deja la lista intacta.
- [ ] Extraer el parser de mensajes IPC y agregar tests para acciones válidas, mensajes incompletos y estado de fijado inválido.
- **Aceptación:** las acciones solo se aceptan desde el documento principal de la pestaña activa; la lista visible siempre refleja el estado real de `Storage`.

### Menú en el overlay (`SCRIPT` de `src/tabs.rs`)
- [ ] Con `:b`, mantener ↑/↓ para recorrer marcadores y `Enter` para abrir. Con la lista cargada y no vacía, `→` sobre la fila seleccionada abre un menú junto a ella.
- [ ] Opciones del menú, en este orden: `Eliminar bookmark` y `Fijar bookmark`/`Desfijar bookmark`. En el menú, ↑/↓ cambian de opción, `Enter` ejecuta, `←` o `Escape` lo cierran y vuelven a la lista conservando la selección; los clics también funcionan.
- [ ] Al elegir eliminar, mostrar confirmación con `Cancelar` seleccionado por defecto y `Eliminar` como opción destructiva. `←`/`Escape` o `Cancelar` vuelven al menú; confirmar envía la acción.
- [ ] Mientras el menú está abierto, consumir el teclado sin mover la selección de la lista y sin cerrar el overlay con `Escape`. `Ctrl+L`, el resto de atajos y el cierre del overlay deben limpiar el estado del menú.
- [ ] Bloquear nuevas acciones mientras se espera la respuesta nativa para evitar dobles pulsaciones. Si la operación tiene éxito, cerrar el menú, actualizar la lista y mostrar el aviso; si falla, mantener la lista y mostrar el error.
- [ ] Mostrar un indicador visual discreto (por ejemplo `★`) en los marcadores fijados.
- [ ] Construir el menú dentro del shadow root existente, sin `innerHTML` y con estilos por `CSSStyleSheet`. Colocarlo fuera de `.list` para que no lo recorte el scroll y cerrarlo si la lista se desplaza o cambia el tamaño de la ventana.
- **Aceptación:** el menú y la confirmación funcionan solo con teclado y también con clic; nunca se ejecuta una acción accidental desde la barra de URL ni desde la página.

### Verificación, documentación y cierre
- [ ] Actualizar `README.md`: atajos de `:b` (`→`, menú, confirmación de borrado, fijar/desfijar), orden de fijados y marca `# omowser:pinned` en `bookmarks.txt`.
- [ ] Verificar con `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` y una prueba de ejecución con `cargo run --release`.
- [ ] Al cerrar, solo tras la confirmación del usuario: actualizar `STATUS.md` y `docs/consumo-recursos.md`, llevar `Cargo.toml`/`Cargo.lock` a `1.1.0`, hacer commit y crear el tag `v1.1.0`; luego `git push && git push --tags`.

### Orden sugerido
1. Modelo, formato y tests de `Storage`.
2. IPC, respuestas nativas y tests de parser.
3. Menú, confirmación y refresco de la lista en el overlay.
4. Documentación, verificación manual del usuario y cierre.

### Verificación manual del usuario (antes de commit/tag)
- [ ] `Ctrl+L` + `:b`: ↑/↓ recorren la lista y `→` abre el menú junto al marcador seleccionado.
- [ ] En el menú, ↑/↓, `Enter`, `←`, `Escape` y clic funcionan sin mover la selección de la lista.
- [ ] Eliminar pide confirmación, `Cancelar`/`Escape` no borra y `Eliminar` borra y actualiza la lista; probar primero, intermedio, último y único marcador.
- [ ] Fijar sube el marcador arriba con indicador; fijar un segundo deja el más reciente primero; desfijar lo quita de los fijados y lo deja al comienzo de los no fijados.
- [ ] Un marcador fijado muestra `Desfijar bookmark` en el menú.
- [ ] El orden y las marcas persisten tras reiniciar; `Ctrl+D` actualiza el título sin alterarlos.
- [ ] Un `bookmarks.txt` existente de v1.0 se carga sin perder marcadores.
- [ ] Atajos existentes, clic en marcadores, ventanas con CSP estricta y rendimiento general sin regresiones.

## Versión 1.2.0 — Página de inicio local y buscador configurable

- **Origen:** pedido del usuario al cierre de v1.1.0: no le gusta la página de inicio de DuckDuckGo; quiere una página de inicio propia para Omowser y que el buscador más liviano (DuckDuckGo Lite) sea el predeterminado del overlay `Ctrl+L`, con opción en la página de inicio para cambiar el buscador por defecto.
- **Estado:** implementada, probada manualmente por el usuario y cerrada con el tag `v1.2.0`. Incluye además la unificación de la barra de búsqueda del inicio con el overlay `Ctrl+L` (barra fijada, `:b` directo a marcadores, `Escape`/clic que solo quitan el foco y selector `Buscador:` con `Tab` + `↑`/`↓` en ciclo) y el handler WebView2 para IPC con `source` `file:`; ver `STATUS.md` y `README.md`.
- **Reglas:** respetar `AGENTS.md` (una versión por vez, sin dependencias nuevas ni frameworks web, sin commit/tag/push hasta que el usuario pruebe personalmente cada funcionalidad). La página de inicio es HTML/CSS/JS estático mínimo escrito a mano, no un framework. Mantener CSP, IPC validado y escritura atómica.
- **Punto de partida:** v1.1.0 (`d499b5d`, tag `v1.1.0`); árbol limpio, 21/21 tests. Referencias actuales: `START_URL`, `SEARCH_URL` y el placeholder del overlay en `src/tabs.rs`; `config_path`, `load_hibernation_timeout` y `parse_hibernation_timeout` al final de `src/tabs.rs`; `storage::write_atomic` privado en `src/storage.rs`.

### Decisiones acordadas
- **Opción 1 — página local editable con respaldo embebido.** En ejecución es igual de ligera que una página embebida pura: carga un `file://` diminuto sin red, sin fuentes ni imágenes externas y sin JS salvo el mínimo del selector. Aporta personalización sin recompilar a cambio de ~5 KB en el binario y una escritura única del archivo por defecto.
- **Resolución de `home.html`:** si existe `home.html` junto al ejecutable (modo portable) se usa esa; si no, `data_dir()/home.html`; si no existe ninguna, se escribe la plantilla embebida en `data_dir()/home.html` y se carga esa (así el usuario siempre tiene un archivo editable; `data_dir()` ya prefiere la carpeta del ejecutable si es escribible).
- **Contenido de la página:** solo buscador centrado y selector de buscador; sin marcadores ni otros accesos.
- **Buscador por defecto compartido:** DuckDuckGo Lite (el más liviano: HTML casi puro, sin JS) para la página de inicio y para el overlay `Ctrl+L`. El selector del inicio cambia el buscador por defecto para ambos, en todas las pestañas abiertas, y lo persiste en `config.txt` con `search_engine=<id>`.
- **Buscadores admitidos (allowlist en Rust; id → nombre → plantilla de búsqueda):**

| id | Nombre | Plantilla (`+ consulta` codificada) |
|---|---|---|
| `duckduckgo-lite` | DuckDuckGo Lite | `https://lite.duckduckgo.com/lite/?q=` |
| `brave` | Brave Search | `https://search.brave.com/search?q=` |
| `google` | Google | `https://www.google.com/search?q=` |
| `startpage` | Startpage | `https://www.startpage.com/sp/search?query=` |
| `mojeek` | Mojeek | `https://www.mojeek.com/search?q=` |

- **Valor por defecto:** `duckduckgo-lite`. Si `config.txt` no existe, no tiene la clave, el valor es desconocido o no se puede leer, se usa el valor por defecto; no se reescribe el archivo hasta que el usuario cambie el buscador.

### Página de inicio y plantilla (`assets/home.html`, `src/home.rs`)
- [ ] Crear `assets/home.html` (plantilla embebida con `include_str!`): `<!doctype html>`, `lang="es"`, `<title>Nueva pestaña</title>`, `meta charset utf-8` y `viewport`, CSS embebido con variables y `@media (prefers-color-scheme: dark)` (fondo neutro, tipografía `system-ui`/`Segoe UI`), buscador centrado (`<form>` + `<input>` con `autofocus`) y debajo `Buscador: <select id="engine" hidden>`.
- [ ] CSP en `<meta http-equiv="Content-Security-Policy">`: `default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; form-action https:`. Sin peticiones de red al cargar: sin imágenes, fuentes, CSS ni scripts externos.
- [ ] Fallback sin IPC/JS (p. ej. abrir `home.html` en otro navegador): formulario GET `action="https://lite.duckduckgo.com/lite/"` con `<input name="q">`; el selector permanece oculto.
- [ ] Con `window.ipc` disponible (Omowser): al cargar, definir `window.__omowserHomeSearchConfig` y `window.__omowserHomeSearchResult` y enviar `window.ipc.postMessage("search-config")`. Al recibir la configuración (`{ engineId, label, template, engines: [{ id, label }, ...] }`), rellenar el `<select>` con `engines`, fijar el valor actual, mostrar el selector y actualizar la plantilla activa. Al enviar el formulario, construir `template + encodeURIComponent(consulta.trim())` y navegar con `location.href`; ignorar consultas vacías.
- [ ] Cambio de buscador: al cambiar el `<select>`, deshabilitarlo mientras se espera respuesta y enviar `window.ipc.postMessage("search-engine\n" + id)`. Con `{ ok, engineId, label, template, message }`: si `ok`, actualizar plantilla/valor actual; si falla, restaurar el `<select>` al `engineId` anterior. El aviso/toast lo muestra el script inyectado a partir de `message`. No permitir dos cambios simultáneos.
- [ ] Crear `src/home.rs`:
  - `pub fn html() -> &'static str` (plantilla embebida).
  - Resolución del archivo y escritura de la plantilla por defecto si falta; errores de E/S a `eprintln!`.
  - `pub fn url() -> String`: devuelve la URL `file:///...` de `home.html` con separadores `/` y percent-encoding de todo byte fuera de `A-Za-z0-9-._~/` y `:` (espacios, `%`, `#`, `?`, tildes/UTF-8, etc.); rutas absolutas con letra de unidad (`C:\...` → `file:///C:/...`). Contemplar rutas UNC si es simple.
  - `pub fn is_home_url(url: &str) -> bool` para validar el documento que pide o cambia la configuración (comparar con la URL de `home.html` resuelta; tolerar mayúsculas/minúsculas de esquema y letra de unidad y normalizar percent-encoding si WebView2 difiere).
  - Tests: resolución portable → datos → creación por defecto; `file_url` con espacios, tildes, `#`, `?`, `%` (p. ej. `C:\Users\Pedro\Proyectos Activos\Omowser\home.html`); `html()` contiene el formulario DuckDuckGo Lite y los hooks del selector; `is_home_url`.

### Configuración y buscadores (`src/config.rs`)
- [ ] Crear `src/config.rs` y mover allí `config_path`, `load_hibernation_timeout` y `parse_hibernation_timeout` desde `src/tabs.rs` (conservar los tests actuales de `parse_hibernation_timeout`).
- [ ] `enum SearchEngine` (derive `Clone, Copy, Debug, PartialEq, Eq`): variantes `DuckDuckGoLite`, `Brave`, `Google`, `Startpage`, `Mojeek`; métodos `id()`, `label()`, `template()`, `ALL`, `Default` = DuckDuckGoLite y `from_id(&str) -> Option<Self>` (comparar `trim().to_ascii_lowercase()` contra los ids de la tabla). Tests de ida y vuelta, id desconocido → `None` y defecto.
- [ ] `Config { hibernation_timeout: Duration, search_engine: SearchEngine }`; `Config::load()` lee `config_path()` y aplica defaults (hibernación inválida → 300 s; buscador ausente o inválido → DuckDuckGoLite). Mantener la regla de `hibernation_secs` (1..=`MAX_HIBERNATION_SECS`; si no, default).
- [ ] `Config::set_search_engine(&mut self, engine) -> io::Result<()>`: actualizar `config.txt` en disco antes de confirmar el estado. Ruta: el archivo existente resuelto por `config_path()`; si no existe ninguno, `data_dir()/config.txt`. Conservar BOM, comentarios y demás líneas/claves (`hibernation_secs`) verbatim; reemplazar la primera línea cuya clave sea `search_engine` (ignorando mayúsculas y espacios alrededor) por `search_engine=<id>`, eliminar duplicados de esa clave o añadir la línea al final si no existe. Escritura atómica reutilizando `storage::write_atomic` (cambiarlo a `pub(crate)` en `src/storage.rs`). Si la escritura falla, devolver error sin cambiar `self.search_engine`.
- [ ] Tests: parseo con ambas claves; valor de buscador desconocido → default; `set_search_engine` crea archivo si no existe, conserva comentarios y `hibernation_secs`, reemplaza un valor existente y escribe formato `search_engine=brave\n`; error de escritura (ruta bloqueada por un archivo) deja el estado en memoria intacto.

### Script inyectado y overlay dinámico (`SCRIPT` en `src/tabs.rs`)
- [ ] Reemplazar la constante `SEARCH_URL` del overlay por estado mutable inicializado a DuckDuckGo Lite (`let searchUrl = "https://lite.duckduckgo.com/lite/?q="; let searchLabel = "DuckDuckGo Lite";`). `go()` usa `searchUrl + encodeURIComponent(value)`. El placeholder del input usa `"Buscar en " + searchLabel + " o escribir una URL"` tanto al crear el overlay como al cambiar el buscador.
- [ ] Agregar al `SCRIPT`:
  - `window.__omowserSetSearchUrl = function (template, label) { ... }`: actualiza `searchUrl`/`searchLabel` y el placeholder del overlay si ya existe.
  - `window.__omowserSearchConfig = function (config) { ... }`: llama a `window.__omowserHomeSearchConfig(config)` si la página la definió.
  - `window.__omowserSearchResult = function (result) { ... }`: si `result.ok` actualiza el buscador activo con `result.template`/`result.label` (afecta el overlay de esa pestaña), llama a `window.__omowserHomeSearchResult(result)` si existe y, si hay `result.message`, lo muestra con `window.__omowserToast`.
- [ ] En `build_webview`/`ensure_webview`: recibir el `SearchEngine` actual y construir el script de inicialización con `format!("{SCRIPT}\nwindow.__omowserSetSearchUrl({}, {});", json_string(engine.template()), json_string(engine.label()))` (usar `crate::storage::json_string`; no interpolar texto sin escapar). Test de que el script generado escapa correctamente plantilla y etiqueta.
- [ ] Al cambiar el buscador con éxito a nivel nativo, evaluar `window.__omowserSetSearchUrl(<template>, <label>)` en **todas** las pestañas con `webview` vivo para que el overlay de pestañas existentes use el nuevo buscador de inmediato; las nuevas ya nacen con la configuración actual.
- [ ] En la página de inicio, `Ctrl+L` sigue abriendo el campo vacío (`pageUrl()` devuelve `""` para `file:`).

### IPC y manejo nativo (`src/tabs.rs`)
- [ ] Extender `IpcMessage` y `parse_ipc_message` (con tests):
  - `"search-config"` exacto → `SearchConfig`.
  - `"search-engine\n<id>"` → `SetSearchEngine(id)`; rechazar si el id está vacío o contiene `\n`/`\r`; la allowlist se valida en el handler.
- [ ] Agregar eventos `Event::SearchConfig { id, source }` y `Event::SetSearchEngine { id, source, engine: String }` y despacharlos desde el `with_ipc_handler`.
- [ ] `Event::SearchConfig`:
  - [ ] Exigir `active_document_matches(id, &source)`.
  - [ ] Evaluar en la pestaña activa `window.__omowserSearchConfig && window.__omowserSearchConfig(<json>)` con `{ "engineId", "label", "template", "engines": [{ "id", "label" }, ...] }` usando `json_string` para escapar.
- [ ] `Event::SetSearchEngine`:
  - [ ] Exigir `active_document_matches(id, &source)` y `home::is_home_url(&source)` (solo la página de inicio local puede cambiar el buscador; ni páginas remotas ni iframes).
  - [ ] Resolver `SearchEngine::from_id(&engine)`; si es `None`, responder `{ "ok": false, "message": "Buscador no válido" }` sin tocar disco ni estado.
  - [ ] Persistir con `Config::set_search_engine`; si falla, `eprintln!` y responder `{ "ok": false, "message": "No se pudo cambiar el buscador" }` sin cambiar el estado.
  - [ ] Si persiste: actualizar `self.search_engine`, aplicar `__omowserSetSearchUrl` a todas las pestañas con WebView vivo y responder al remitente evaluando `window.__omowserSearchResult && window.__omowserSearchResult(<json>)` con `{ "ok": true, "engineId", "label", "template", "message": "Buscador cambiado a <label>" }`.
- [ ] Ajustar `same_document` para URLs `file:` si hace falta: debe aceptar `source == current` para la URL `file:///.../home.html` real que reporta `webview.url()` (no rechazar por esquema), y seguir rechazando `about:blank`, cadenas vacías, iframes y URLs distintas. Verificar manualmente y agregar test con URLs `file:` equivalentes; normalizar mayúsculas de esquema/unidad y `%xx` si WebView2 no coincide byte a byte.

### Integración de pestañas (`src/tabs.rs`, `src/main.rs`)
- [ ] `src/main.rs`: agregar `mod config;` y `mod home;`.
- [ ] `Browser`: cargar `Config::load()` al iniciar; guardar el `SearchEngine` actual en el estado y usar el `hibernation_timeout` de la configuración en lugar de `load_hibernation_timeout()`; `hibernate_expired` y `next_hibernation` siguen usando el timeout.
- [ ] `open_tab()`: asignar `url: crate::home::url()` a cada pestaña nueva; eliminar `START_URL` y la carga de `https://duckduckgo.com`.
- [ ] `build_webview`: recibir el `SearchEngine` actual y el script generado; mantener el orden actual (crear WebView sin URL, `blocker::attach`, `load_url`); no romper el bloqueo de red ni `with_new_window_req_handler`.
- [ ] Comportamiento que debe conservarse: `Ctrl+T` abre el inicio local; `Ctrl+R` recarga `file://`; `Alt+←/→` navegan historial (volver de resultados al inicio); hibernación guarda la URL `file://` y al reactivar recarga el inicio; resize, foco y título (`[1/1] Nueva pestaña` con `<title>Nueva pestaña</title>`); `Ctrl+D` no guarda el inicio porque no es `http(s)`; el bloqueador no interfiere con `file://` (host vacío).

### Documentación, verificación y cierre
- [ ] Actualizar `README.md`: atajo `Enter` "busca en el buscador por defecto (DuckDuckGo Lite)"; sección de página de inicio (resolución, edición y borrado de `home.html`), selector de buscador, clave `search_engine` y valores admitidos; aclarar que el inicio no muestra marcadores y que los cambios en `home.html` se ven con `Ctrl+R` o en una pestaña nueva.
- [ ] Verificar: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` y `cargo run --release`.
- [ ] Medir y documentar en `docs/consumo-recursos.md`: pestaña de inicio local frente a la página anterior de DuckDuckGo (Working Set, Private Bytes, procesos, CPU) y delta de tamaño de `target\release\omowser.exe`.
- [ ] Al cerrar, solo tras la confirmación del usuario: actualizar `STATUS.md` (versión actual `1.2.0`), llevar `Cargo.toml`/`Cargo.lock` a `1.2.0`, hacer commit, crear el tag `v1.2.0` y ejecutar `git push && git push --tags`.

### Orden sugerido
1. `Config`/`SearchEngine` y tests (mover la lectura de hibernación).
2. `home.rs` + `assets/home.html` y tests; integrar `home::url()` en `open_tab()`.
3. Script inyectado dinámico + `build_webview` con el buscador actual.
4. IPC `search-config`/`search-engine`, validación, persistencia y respuesta.
5. Selector y buscador en `assets/home.html`, pruebas manuales.
6. README, mediciones, prueba manual del usuario y cierre.

### Verificación manual del usuario (antes de commit/tag)
- [ ] Primer arranque sin `home.html` ni `config.txt`: se crea `home.html` en la carpeta de datos activa y la pestaña inicial carga al instante aun sin red.
- [ ] Escribir una búsqueda en la página de inicio y pulsar `Enter` navega a resultados de DuckDuckGo Lite; con `Ctrl+L`, escribir una búsqueda y pulsar `Enter` también.
- [ ] El selector de la página de inicio lista los 5 buscadores; cambiar a Brave/Google/etc. muestra aviso, actualiza la página, el overlay de pestañas existentes y nuevas usa el nuevo buscador, y tras reiniciar se mantiene; `config.txt` contiene `search_engine=<id>` sin perder `hibernation_secs` ni comentarios.
- [ ] `config.txt` con `search_engine=invalido` o sin la clave → DuckDuckGo Lite; cambio con configuración no escribible → aviso y selector revertido.
- [ ] Editar `home.html` (por ejemplo color o título) se refleja con `Ctrl+R` o pestaña nueva; borrar `home.html` regenera la plantilla por defecto al abrir la siguiente pestaña.
- [ ] `Ctrl+T/W/Tab`, `Ctrl+Shift+Tab`, `Alt+←/→` (volver al inicio desde resultados), `Ctrl+R`, `Ctrl+D` en webs https, hibernación (el inicio restaurado sigue siendo local) y redimensionado/foco sin regresiones.
- [ ] La página de inicio no hace peticiones de red al cargar (CSP y sin recursos externos), no muestra marcadores y el overlay sigue funcionando en sitios con CSP estricta.

## Versión 1.3.0 — Ayuda de atajos de teclado con F1

- **Origen:** pedido del usuario al cierre de v1.2.0: quiere un cartel tipo pop-up con todos los atajos de teclado, agrupados por tipo, que se abra con `F1` por delante de la pestaña actual sin ocupar toda la pantalla, con el fondo desenfocado de forma sutil pero clara. Debe cerrarse con una `X`, con clic en el fondo, con `Escape`, con `F1` de nuevo y ante cualquier manipulación de pestañas (`Ctrl+T`, `Ctrl+W`, `Ctrl+Tab`, etc.). En la página de inicio debe aparecer abajo al centro una pista minimalista sobre `F1`.
- **Estado:** implementada, probada manualmente por el usuario y cerrada con el tag `v1.3.0`. Incluye el cartel compacto en tres columnas (dos o una en ventanas angostas) para que los atajos entren sin scroll en ventanas normales; ver `STATUS.md` y `README.md`.
- **Reglas:** respetar `AGENTS.md` (una versión por vez, sin dependencias nuevas ni frameworks web, sin commit/tag/push hasta que el usuario pruebe personalmente cada funcionalidad). Mantener CSP estricta, IPC validado, escritura atómica y el subconjunto mínimo de HTML/CSS/JS escrito a mano.
- **Punto de partida:** v1.2.0 (commit `f9a7cca`, tag `v1.2.0`); árbol limpio, 37/37 tests. Casi todo el cambio vive en el `SCRIPT` inyectado de `src/tabs.rs`; `assets/home.html` no se modifica.

### Decisiones acordadas
- La ayuda es UI inyectada en el documento de la pestaña activa (shadow root cerrado), igual que el overlay `Ctrl+L`. No crea WebViews, procesos, funciones globales nuevas ni mensajes IPC nuevos, y no requiere estado nativo.
- El popup es una tarjeta centrada que **no ocupa toda la pantalla**. Una capa de fondo cubre el viewport para atenuar y desenfocar la página y bloquear la interacción con lo que queda detrás.
- **Clic en el fondo cierra el cartel** (corrección expresa del usuario). Un clic dentro de la tarjeta no lo cierra. El clic en el fondo no debe llegar a la página, ni cerrar el overlay `Ctrl+L` ni el menú de marcadores que estén debajo; solo cierra la ayuda.
- La ayuda se cierra con la `X`, con clic en el fondo, con `Escape`, con `F1` de nuevo y con cualquier atajo de navegador distinto de `F1` (en particular `Ctrl+T`, `Ctrl+W`, `Ctrl+Tab` y `Ctrl+Shift+Tab`): primero se cierra la ayuda y luego se ejecuta la acción normalmente.
- La pista del inicio es texto inyectado por Omowser, no markup editable de `home.html`: así aparece también en `home.html` ya existentes o personalizados. Texto acordado: `F1 · Atajos de teclado`.
- Sin dependencias nuevas. La verificación de la interacción DOM es manual; los tests Rust comprueban la presencia de la ayuda y de la pista en el script inyectado y que no se rompa el resto.

### Interfaz de ayuda (`SCRIPT` de `src/tabs.rs`)
- [x] Crear un host propio (por ejemplo `__omowser_help__`) con shadow root cerrado, creado una sola vez y oculto por defecto. Construir todo con `createElement`/`textContent`, sin `innerHTML`, y aplicar CSS con `installStyles` (`CSSStyleSheet` + `replaceSync` y fallback a `<style>`), para seguir funcionando con CSP estricta.
- [x] Ordenar las capas con constantes explícitas para que la ayuda quede siempre por encima del overlay `Ctrl+L` y del toast, sin depender del orden de creación en el DOM: overlay `2147483645`, toast `2147483646`, ayuda `2147483647` y pista del inicio por debajo (por ejemplo `2147483640`, con `pointer-events:none`).
- [x] Estructura de la ayuda: capa de fondo a pantalla completa y tarjeta centrada como hermanas dentro del shadow root. La capa de fondo usa `position:fixed; inset:0`, un velo oscuro suave (por ejemplo `rgba(0,0,0,0.32)`) y `backdrop-filter:blur(6px)` (desenfoque sutil pero claramente visible). La tarjeta no debe recibir el blur.
- [x] Tarjeta: `width:min(760px, calc(100vw - 32px))`, `max-height:min(80vh, 660px)`, borde redondeado, fondo oscuro neutro coherente con los overlays existentes y sombra. Cabecera fija con título `Atajos de teclado` y botón `X` (`<button type="button">`, `aria-label="Cerrar ayuda"`, sin caracteres raros), fuera del área con scroll para que siempre quede visible. El cuerpo tiene `overflow-y:auto` y `overscroll-behavior:contain`.
- [x] Las secciones se muestran en grilla de dos columnas cuando hay ancho suficiente y en una sola columna en ventanas angostas. Cada fila muestra las teclas como chips `<kbd>` y la acción como texto. Nada de imágenes, fuentes externas ni recursos de red.
- [x] Accesibilidad y foco: la tarjeta lleva `role="dialog"`, `aria-modal="true"` y `aria-labelledby` apuntando al título. Al abrir, guardar `document.activeElement`, enfocar el botón `X` y mantener `Tab` atrapado dentro del diálogo (con la `X` como único control enfocable, `Tab`/`Shift+Tab` no salen de él). Al cerrar, devolver el foco al elemento anterior si sigue conectado; si no, al campo del overlay `Ctrl+L` si está abierto, o soltarlo.
- [x] Clic en el fondo: listener en la capa de fondo que, si `event.target` es exactamente esa capa, llama a `closeHelp()`. Un clic en la tarjeta o en la `X` no burbujea como clic de fondo; la `X` cierra explícitamente.
- [x] Mientras la ayuda está abierta, bloquear la interacción de fondo: los eventos de puntero y rueda sobre la capa de fondo no deben activar enlaces, botones ni scroll de la página; la rueda sobre la tarjeta desplaza solo el contenido interno. El overlay `Ctrl+L` y su menú de marcadores conservan su estado y no reaccionan mientras la ayuda está encima.

### Contenido de la ayuda
- [x] Definir las secciones y filas como datos JS (`HELP_SECTIONS`) cerca de `OVERLAY_CSS` y renderizarlas una sola vez con DOM seguro. Contenido mínimo:

| Sección | Atajos |
|---|---|
| Navegación | `Ctrl+L`: abrir barra de URL o búsqueda · `Enter`: navegar o buscar en la barra · `Esc`: cerrar la barra o volver de la lista de marcadores · `Alt+←`: atrás · `Alt+→`: adelante · `Ctrl+R`: recargar |
| Pestañas | `Ctrl+T`: nueva pestaña · `Ctrl+W`: cerrar pestaña (la última cierra Omowser) · `Ctrl+Tab`: siguiente pestaña · `Ctrl+Shift+Tab`: pestaña anterior |
| Marcadores | `Ctrl+D`: guardar o actualizar la página actual · `:b`: listar marcadores (desde la barra o el inicio) · `↑`/`↓`: recorrer la lista o el menú · `Enter`: abrir marcador o ejecutar opción · `→`: abrir el menú del marcador seleccionado · `←`/`Esc`: volver o cerrar el menú · en la confirmación de borrado, `←`/`Esc` cancela y `Enter` confirma la opción seleccionada (`Cancelar` queda seleccionado por defecto) |
| Inicio y buscador | `Tab`: ir al selector de buscador · `↑`/`↓`: cambiar de buscador en ciclo |
| Ayuda | `F1`: abrir o cerrar la ayuda · `Esc`: cerrar la ayuda |

- [x] Los textos deben coincidir con los atajos reales de `matchShortcut`, `runShortcut` y `README.md`; si durante la implementación se detecta algún atajo existente que falte, incluirlo en la sección correspondiente.
- [x] No incluir en la tarjeta botones que ejecuten acciones: la `X` es el único control interactivo. Los cierres son la `X`, el clic en el fondo, `F1`, `Esc` y los atajos de navegador.

### Teclado, cierre y coordinación con overlays
- [x] Agregar `F1` a `matchShortcut`: sin `Ctrl`, `Alt` ni `Shift` (`code === "F1"` o `key === "F1"`) devuelve `"help"`. Debe comprobarse antes o después de los demás atajos sin interferir con `Ctrl+F1`, etc.
- [x] Centralizar el cierre en `runShortcut`: si la acción es `"help"`, alternar la ayuda (abrir si está cerrada, cerrar si está abierta). Para cualquier otra acción, si la ayuda está abierta, cerrarla primero y después ejecutar la acción existente. Así quedan cubiertos todos los atajos, incluidos los reenviados desde iframes por `postMessage`.
- [x] En el listener global de `keydown` (captura), mientras la ayuda esté abierta:
  - `F1` cierra la ayuda; ignorar `event.repeat` para que mantener `F1` apretado no abra/cierre en bucle.
  - `Escape` cierra solo la ayuda, sin cerrar ni modificar el overlay `Ctrl+L`, la lista o el menú de marcadores que estén debajo.
  - Cualquier otro atajo de navegador (`Ctrl+L`, `Ctrl+D`, `Ctrl+R`, `Alt+←/→`, `Ctrl+T`, `Ctrl+W`, `Ctrl+Tab`, `Ctrl+Shift+Tab`) cierra la ayuda y ejecuta su acción normal.
  - Cualquier otra tecla se consume (`preventDefault` + `stopImmediatePropagation`) y no llega a la página ni a los overlays inferiores. `Tab` mantiene el foco dentro del diálogo.
- [x] Extender el bloqueo de `keypress`/`keyup` para que tampoco lleguen a la página eventos mientras la ayuda está abierta o se están cerrando sus overlays.
- [x] En los handlers existentes de `focusin` y `pointerdown` del overlay `Ctrl+L`, saltear su lógica cuando la ayuda esté abierta: el foco no debe ser devuelto al campo de URL mientras se navega la ayuda, y un clic en el fondo de la ayuda no debe ocultar el overlay que está debajo. En la página de inicio la barra fijada sigue visible al cerrar la ayuda.
- [x] Al abrir la ayuda con el overlay `Ctrl+L`, la lista de marcadores o el menú ya abiertos, no limpiar su estado: al cerrar la ayuda deben seguir como estaban y recuperar el foco correspondiente. En el inicio, `Escape` con la ayuda abierta cierra solo la ayuda; un segundo `Escape` vuelve al comportamiento normal de la barra fijada.
- [x] En iframes, `F1` se reenvía por el mecanismo existente `postMessage({ __omowserShortcut: "help" })`; el frame principal abre la ayuda. La ayuda nunca se construye dentro de un iframe.
- [x] Si la pestaña se cierra, se cambia de pestaña, se navega o se recarga, el documento se destruye o reemplaza y la ayuda desaparece con él. Además, el cierre explícito previo a `Ctrl+Tab`/`Ctrl+Shift+Tab` garantiza que al volver a la pestaña original la ayuda ya no esté abierta.
- [x] No agregar mensajes IPC ni funciones en `window` para abrir/cerrar la ayuda; todo el estado y la UI son locales al `SCRIPT`.

### Pista en la página de inicio
- [x] En el frame principal, cuando `isHomePage` sea verdadero (la página local `file:`), crear una sola vez un host propio (por ejemplo `__omowser_home_help_hint__`) con shadow root cerrado y CSS vía `installStyles`. No modificar `assets/home.html` ni los archivos `home.html` del usuario.
- [x] Mostrar abajo al centro, con `position:fixed; left:50%; bottom:14px; transform:translateX(-50%)`, el texto exacto `F1 · Atajos de teclado`, en tipografía chica (por ejemplo 12 px), color gris atenuado y adaptable a tema claro/oscuro con `@media (prefers-color-scheme: dark)`. `pointer-events:none` para no bloquear el buscador, el selector ni la selección de texto; nada de fondo, borde ni botón.
- [x] La pista debe quedar por debajo de la capa de blur de la ayuda (se ve desenfocada cuando el cartel está abierto) y no debe aparecer en páginas `http(s)` ni en iframes. Debe verse también con `home.html` existentes de versiones anteriores y con plantillas editadas por el usuario, siempre que la página siga siendo el inicio local.
- [x] No depender de que `document.body` exista al ejecutar el script: agregar los hosts a `document.documentElement` (o esperar `DOMContentLoaded` si hace falta) y tolerar que el documento se esté cargando.

### Tests y verificación automática
- [x] Mantener los 37 tests existentes en verde.
- [x] Agregar tests Rust en `src/tabs.rs` que comprueben que `SCRIPT` incluye: la acción `"help"` asociada a `F1`, las cinco secciones de la tabla, los textos de la pista del inicio, el botón/etiqueta de cierre y la comprobación de clic en la capa de fondo. No agregar dependencias ni un harness JS nuevo.
- [x] Verificar con `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` y una ejecución con `cargo run --release`.
- [x] Si en la prueba manual `F1` no llegara al `keydown` de la página porque WebView2 lo intercepta, agregar el manejo nativo de `AcceleratorKeyPressed` en el WebView activo (mismas bindings `webview2-com`/`windows` ya usadas, sin crates nuevos) para inyectar la misma ayuda, sin duplicar el toggle. Confirmar primero el camino simple por `SCRIPT`.

### Documentación, medición y cierre
- [x] Actualizar `README.md` al cerrar: agregar `F1` a la tabla de atajos, describir el popup (secciones, `X`, clic en el fondo, `Esc`, `F1`, cierre al manipular pestañas) y la pista `F1 · Atajos de teclado` del inicio, aclarando que se inyecta también en `home.html` personalizados.
- [x] Medir y documentar en `docs/consumo-recursos.md`: delta de tamaño de `target\release\omowser.exe` respecto de `557.568 bytes` de 1.2.0 y consumo (Working Set, Private Bytes, procesos y CPU) con el inicio y la ayuda abierta/cerrada. La ayuda es DOM dentro del WebView activo: no debe agregar procesos ni WebViews.
- [x] Al cerrar, solo tras la confirmación del usuario: actualizar `PLAN.md` (marcar tareas), `STATUS.md` (versión actual `1.3.0`, estructura y notas), llevar `Cargo.toml`/`Cargo.lock` a `1.3.0`, hacer commit, crear el tag `v1.3.0` y ejecutar `git push && git push --tags`.

### Orden sugerido
1. Constantes de capas, UI/CSS de la ayuda, secciones y pista del inicio dentro de `SCRIPT`.
2. Estado de apertura/cierre, teclado, clic en el fondo, foco y coordinación con los handlers del overlay `Ctrl+L`; `F1` en `matchShortcut` y cierre centralizado en `runShortcut`.
3. Tests Rust de presencia en el script y verificación automática completa.
4. Prueba manual del usuario, documentación, mediciones y cierre de versión.

### Verificación manual del usuario (antes de commit/tag)
- [x] En el inicio y en una web `https`, `F1` abre el cartel por delante de la pestaña actual: la tarjeta está centrada, no ocupa toda la pantalla y el fondo se ve atenuado y desenfocado de forma sutil pero clara.
- [x] La `X` cierra con el mouse; `Esc` cierra; `F1` de nuevo cierra; mantener `F1` apretado no hace parpadear el cartel; clic en el fondo cierra el cartel.
- [x] Un clic dentro de la tarjeta no cierra; clic en el fondo con el overlay `Ctrl+L` abierto en una web solo cierra la ayuda (el overlay sigue abierto y recupera foco); en el inicio la barra fijada sigue visible.
- [x] Con la ayuda abierta, teclas comunes (letras, `Espacio`, flechas, `Enter`) no llegan a la página ni mueven la selección de la barra o del menú de marcadores que estén debajo; la rueda sobre el fondo no desplaza la página y el contenido de la tarjeta sí se desplaza si no entra completo.
- [x] `Ctrl+T`, `Ctrl+W`, `Ctrl+Tab` y `Ctrl+Shift+Tab` con la ayuda abierta cierran la ayuda y ejecutan la acción; al volver a la pestaña original la ayuda no reaparece. `Ctrl+L`, `Ctrl+D`, `Ctrl+R` y `Alt+←/→` también la cierran y hacen lo suyo.
- [x] Con el foco dentro de un iframe, `F1` abre la ayuda del frame principal; en ventanas angostas las secciones pasan a una columna y la `X` sigue visible.
- [x] La ayuda se ve y funciona en un sitio con CSP estricta (`style-src` sin `unsafe-inline`).
- [x] En el inicio, abajo al centro se lee `F1 · Atajos de teclado` de forma minimalista, se adapta a tema claro/oscuro, no bloquea clics ni selección, aparece con un `home.html` existente/editado y no aparece en webs externas; queda desenfocada cuando se abre la ayuda.
- [x] Todos los atajos existentes (`Ctrl+T/W/Tab/Shift+Tab`, `Ctrl+L`, `:b`, menú de marcadores, `Ctrl+D`, `Alt+←/→`, `Ctrl+R`), la página de inicio, el selector de buscador, la hibernación y el bloqueador siguen funcionando sin regresiones.

## Versión 1.4.0 — Instalador de Windows e identidad de aplicación

- **Origen:** pedido del usuario para formalizar Omowser: que se pueda descargar de GitHub Releases, instalar y ejecutar como Chrome o Edge, aparecer en el menú Inicio y en el buscador de aplicaciones de Windows, y revisar la posibilidad de unificar los procesos de WebView2 en el Administrador de tareas.
- **Estado:** implementada, probada manualmente por el usuario y cerrada con el tag `v1.4.0`. Incluye recursos/identidad, rutas instalado/portable, instalador Inno Setup 6, workflow de release en borrador y documentación; ver `STATUS.md`, `README.md` y `docs/consumo-recursos.md`.
- **Reglas:** respetar `AGENTS.md` (una versión por vez, sin frameworks web, sin dependencias de runtime nuevas salvo las aquí aprobadas, sin commit/tag/push hasta que el usuario pruebe personalmente cada funcionalidad). Mantener CSP estricta, IPC validado, escritura atómica y bajo consumo de recursos.
- **Punto de partida:** v1.3.0 (commit `36d0881`, tag `v1.3.0`); en ese commit el árbol quedó limpio y con 41/41 tests. `PLAN.md` es el plan vigente; `STATUS.md` mantiene 1.3.0 como versión actual. El repo `elpedrito95/Omowser` es privado, no tiene releases y no hay icono ni recursos Windows. En este equipo está instalado Inno Setup 6.7.3 (`ISCC.exe` en `%LOCALAPPDATA%\Programs\Inno Setup 6`) y existe `rc.exe` del Windows SDK. Verificado en el código local de `tao` 0.38.0: existe `tao::window::IconExtWindows::from_resource(ordinal: u16, size: Option<PhysicalSize<u32>>)`; `winresource` asigna el icono principal con ID 1.

### Decisiones acordadas
- **Distribución:** solo instalador `.exe` por release (`Omowser-Setup-<versión>.exe`); no se publica ZIP portable. El modo portable técnico se conserva cuando el ejecutable se ejecuta fuera de una instalación (por ejemplo `target\release\omowser.exe`).
- **Repositorio:** el usuario lo hará público él mismo con otro agente tras revisar que no haya nada sensible. Este trabajo no cambia la visibilidad del repo, no crea releases manualmente y no hace push sin la confirmación del usuario.
- **Navegador predeterminado:** no registrar `http`/`https` ni asociar tipos de archivo; no implementar apertura de URLs recibidas por argumento. Solo instalación, ejecución normal, menú Inicio, buscador de aplicaciones y `Win+R omowser`.
- **Firma de código:** sin certificado. Se acepta el aviso de SmartScreen ("Windows protegió tu PC"); documentar cómo continuar y que una versión futura puede añadir firma sin cambiar el diseño.
- **Administrador de tareas:** descartado MSIX, paquete disperso o cualquier identidad de paquete. Se corrige la identidad visible de Omowser (icono, nombre, edición, versión y AUMID), pero **no se promete unificar los procesos WebView2**: `msedgewebview2.exe` seguirá apareciendo como grupo "Administrador de WebView2" separado en Windows 11 26H2. Documentarlo como limitación conocida; no usar `--single-process` ni opciones no soportadas.
- **Datos instalado vs portable:** la marca de instalación anula toda la lógica portable. En modo instalado, marcadores, configuración, blocklist, `home.html` y perfil WebView2 se resuelven **solo** en `%LOCALAPPDATA%\Omowser`; no se consultan archivos junto al `.exe` (ni el perfil legado `omowser.exe.WebView2` ni archivos sueltos en `Programs\Omowser`). Sin marca de instalación se conserva exactamente el comportamiento portable actual (junto al `.exe` si se puede escribir, con el fallback actual). La resolución se hace con funciones puras y testeables, sin tocar el disco.
- **Icono y marca:** icono simple con la letra «O», legible a 16, 32 y 48 px y con variante de 256 px para el ejecutable; producto `Omowser`, editor/empresa `elpedrito95`, AUMID `elpedrito95.Omowser`. El icono de ventana y barra de tareas usa primero el recurso ya embebido por `winresource`, sin buffer RGBA ni bytes extra; prohibido embeber un RGBA de 256×256.
- **Actualizaciones:** manuales. Cada versión publica un instalador nuevo que se ejecuta encima del anterior conservando los datos; sin comprobador de versiones ni descarga automática.
- **Instalador:** Inno Setup 6, por usuario y sin administrador, en `%LOCALAPPDATA%\Programs\Omowser`, en español (`Spanish.isl`). Acceso directo obligatorio en el menú Inicio; acceso directo al escritorio opcional y desmarcado por defecto; alta en Aplicaciones instaladas y desinstalador; `AppID` fijo; `CloseApplications=yes` y `RestartApplications=no`; `App Paths` para `Win+R`; la marca se instala desde `[Files]`. El desinstalador elimina siempre programa, marca, accesos directos, `App Paths`, entrada de Aplicaciones instaladas y la carpeta `Programs\Omowser` sin residuos, y pregunta si borrar también `%LOCALAPPDATA%\Omowser` (por defecto **No**, conservar datos; si se responde Sí se borra la carpeta completa, incluido el perfil WebView2).
- **Herramientas de compilación aprobadas:** Inno Setup 6 y la dependencia **solo de compilación** `winresource` (recursos Windows). No se añaden crates nuevos de runtime; solo se habilita la feature `Win32_UI_Shell` en la dependencia `windows` ya existente para el AUMID.
- **Workflow de release:** `.github/workflows/release.yml` con `gh release create` y release en borrador; `workflow_dispatch` permite probar la compilación del instalador sin crear release; `permissions: contents: write` solo en el job de publicación. Runner `windows-latest` verificado (imagen Windows Server 2025 del 2026-12-13) con InnoSetup 6.7.1 preinstalado; el workflow no instala nada por defecto y solo usaría `choco install innosetup` como respaldo si faltara `ISCC.exe`.
- **Versión:** única fuente en `Cargo.toml`. `winresource` toma `CARGO_PKG_VERSION` y el `.iss` recibe la versión con `/DAppVersion=...`; no se repite `1.4.0` a mano en otros archivos. Usar `1.4.0` en `Cargo.toml`/`Cargo.lock` durante la implementación y las pruebas para que ejecutable, recursos e instalador de prueba lleven esa versión; confirmarlo al cierre.
- **Migración desde 1.3.0:** solo la usa el usuario, así que no se implementa migración automática; se agrega una nota breve en `README.md` sobre cómo copiar los archivos de datos a `%LOCALAPPDATA%\Omowser`.

### 1. Recursos, icono e identidad (`assets/`, `build.rs`, `Cargo.toml`, `src/`)
- [x] Crear `assets/omowser.ico` multi-resolución con el icono simple acordado (16, 32, 48 y 256 px; el de 256 en formato PNG comprimido estándar de ICO para que el recurso ocupe solo unos KB). Es la única fuente del icono: no crear buffers RGBA ni constantes de píxeles en el código.
- [x] Icono de ventana y barra de tareas: usar `tao::window::IconExtWindows::from_resource(1, None)` (API verificada en `tao` 0.38.0, coincide con el ID 1 que asigna `winresource::WindowsResource::set_icon`) y pasar el resultado a `WindowBuilder::with_window_icon`. Si la carga del recurso fallara, continuar sin icono explícito (la ventana conserva el icono del ejecutable) sin caer a un RGBA embebido; no agregar buffer RGBA ni bytes extra al binario. Dejar comentario breve del motivo y del ordinal 1.
- [x] Definir el AUMID `elpedrito95.Omowser` y llamar a `SetCurrentProcessExplicitAppUserModelID` en `src/main.rs` una vez al arrancar, **antes de crear la ventana** (`window::create`); habilitar la feature `Win32_UI_Shell` de `windows`. No hacer fallar la app si Windows devuelve error.
- [x] Añadir `winresource` en `[build-dependencies]` y `build.rs` para incrustar:
  - Icono del ejecutable e icono del instalador (`set_icon("assets/omowser.ico")`, ID 1).
  - `VERSIONINFO`: `ProductName`/`FileDescription` = `Omowser`, `CompanyName` = `elpedrito95`, `InternalName` = `omowser`, `OriginalFilename` = `omowser.exe`, versión de archivo y producto desde `CARGO_PKG_VERSION` (4 componentes `1.4.0.0`), copyright neutro del proyecto.
  - Manifiesto mínimo `assets/omowser.manifest` con `set_manifest_file`: solo `asInvoker` y `supportedOS` de Windows 10/11 (`{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}`). No declarar DPI awareness (`tao` ya lo maneja en runtime).
- [x] Agregar a `.gitignore` `/dist/` y cualquier artefacto/marca local de prueba del instalador; no ignorar los archivos versionados de `assets/` ni `installer/`.

### 2. Datos: instalado frente a portable (`src/storage.rs`, `src/home.rs`, `src/config.rs`, `src/blocker.rs`)
- [x] Crear `installer/installed.marker` (archivo vacío versionado) y hacer que el instalador lo copie a `{app}\installed.marker` desde `[Files]` (sin código Pascal para crearlo). La desinstalación lo elimina siempre (Inno Setup lo registra como archivo instalado; además `[UninstallDelete]` asegura la limpieza de `{app}`).
- [x] En `src/storage.rs`, separar la resolución de rutas en funciones puras que no toquen el disco y reciban todos los hechos como parámetros:
  - `resolve_data_dir(exe_dir, marca_existe, local_appdata, carpeta_escribible) -> PathBuf`: si `marca_existe` devuelve siempre `local_appdata/Omowser` (ignorando `carpeta_escribible`); si no, devuelve `exe_dir` cuando `carpeta_escribible` o `local_appdata/Omowser` si no. La carpeta base `local_appdata` se resuelve fuera (con el fallback a temp actual si `LOCALAPPDATA` falta).
  - `resolve_profile_dir(...) -> PathBuf`: recibe `exe_dir`, nombre del exe, `marca_existe`, `local_appdata`, `carpeta_escribible`, `perfil_legado_existe` y `perfil_portable_existe`. En modo instalado devuelve siempre `local_appdata/Omowser/WebView2` sin mirar el perfil legado ni el portable junto al exe; sin marca conserva exactamente la prioridad actual (legado `omowser.exe.WebView2` → `WebView2` → `WebView2` junto al exe si es escribible → `data_dir/WebView2`).
  - Helper puro común para resolver un archivo de datos (`config.txt`, `home.html`, `blocklist.txt`) recibiendo `exe_dir`, `data_dir`, `marca_existe`, nombre, `portable_existe` y `data_existe`: en modo instalado devuelve siempre la ruta dentro de `data_dir` sin consultar la carpeta del exe; sin marca reproduce exactamente la lógica actual de cada consumidor (prioridad del archivo junto al exe, luego datos, y el fallback de `config_path` al portable cuando no existe ninguno).
- [x] Convertir `data_dir()`, `profile_dir()`, `is_installed()` y las resoluciones de `config_path()`, `home::resolved_path()` y `blocker::resolved_file()` en envoltorios finos que consulten el disco, armen los parámetros booleanos y llamen a las funciones puras. En modo instalado no ejecutar la prueba de escritura (`is_dir_writable`) ni comprobar archivos o perfiles junto al exe; solo comprobar la existencia de `installed.marker`. Mantener la creación de carpetas/archivos por defecto y los errores a `eprintln!` en los envoltorios, no en las funciones puras.
- [x] En modo instalado, `bookmarks.txt`, `config.txt`, `blocklist.txt`, `home.html` (y su plantilla por defecto si falta) y el perfil `WebView2` se leen y escriben solo en `%LOCALAPPDATA%\Omowser`; un archivo suelto junto al `.exe` (salvo el ejecutable y la propia marca) o un perfil `omowser.exe.WebView2` en `Programs\Omowser` no se usan.
- [x] Tests unitarios en `src/storage.rs` (sin dependencias nuevas y sin tocar el disco, usando solo las funciones puras):
  - Modo instalado ignora archivos y perfiles junto al exe: aun con `carpeta_escribible=true`, `portable_existe=true` y `perfil_legado_existe=true`, todas las rutas resuelven en `%LOCALAPPDATA%\Omowser` y el perfil en `%LOCALAPPDATA%\Omowser\WebView2`.
  - Modo portable conserva exactamente el comportamiento actual: carpeta del exe escribible → datos junto al exe; prioridad del perfil legado `omowser.exe.WebView2` y luego `WebView2`; archivos junto al exe con prioridad sobre datos; carpeta no escribible → fallback a `%LOCALAPPDATA%\Omowser` y perfil `WebView2`.
  - Precedencia entre modos: con marca presente siempre gana el modo instalado aunque el exe sea escribible o existan archivos/perfiles portables; sin marca nunca se fuerza el modo instalado.
  - Mantener en verde los 41 tests actuales (los tests de `home`/`config`/`blocker` existentes deben seguir pasando sin cambiar su comportamiento portable).
- [x] Documentar en `README.md` al cierre la regla instalado/portable y una nota breve de migración desde 1.3.0: con la app cerrada, copiar `bookmarks.txt`, `config.txt`, `blocklist.txt` y `home.html` desde la carpeta del ejecutable de 1.3.0 (p. ej. `target\release`) a `%LOCALAPPDATA%\Omowser`; el perfil de WebView2 no hace falta copiarlo porque se regenera. No agregar código de migración.

### 3. Instalador con Inno Setup (`installer/omowser.iss`, `installer/installed.marker`, `scripts/build-installer.ps1`)
- [x] Crear `installer/omowser.iss` para Inno Setup 6:
  - `AppId` fijo `{{48001023-fc86-4aa7-8393-5c3d6fbce748}` (GUID acordado con el usuario, no cambiarlo entre versiones) para que reinstalar/actualizar no duplique la entrada de Aplicaciones instaladas.
  - `AppName=Omowser`, `AppVersion={#AppVersion}` recibida exclusivamente con `/DAppVersion=...` (error de preprocesador si no se pasa; no escribir `1.4.0` a mano en el `.iss`), `AppPublisher=elpedrito95`, `PrivilegesRequired=lowest`, `DefaultDirName={localappdata}\Programs\Omowser`, `DefaultGroupName=Omowser`, sin página de selección de grupo.
  - `CloseApplications=yes` y `RestartApplications=no`: el instalador cierra Omowser antes de reemplazar el ejecutable y no lo reabre automáticamente al terminar.
  - Idioma español: `[Languages]` con `MessagesFile: "compiler:Languages\Spanish.isl"` (incluido en Inno Setup 6); textos y accesos directos en español.
  - Icono del instalador y desinstalador: `SetupIconFile=assets\omowser.ico`, `UninstallDisplayIcon={app}\omowser.exe`, salida `Omowser-Setup-{#AppVersion}.exe` en `dist\`.
  - `[Files]`: instalar solo `omowser.exe` (desde `target\release`) y `installer\installed.marker` en `{app}` con `Flags: ignoreversion`; no empaquetar ni descargar WebView2 Runtime.
  - `[Icons]`: acceso directo obligatorio `{autoprograms}\Omowser.lnk` y acceso directo al escritorio opcional en `[Tasks]` desmarcado por defecto; ambos con `IconFilename: "{app}\omowser.exe"`, `WorkingDir: "{app}"` y `AppUserModelID: "elpedrito95.Omowser"` (idéntico al del código).
  - `[Registry]`: `HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\omowser.exe` apuntando a `{app}\omowser.exe` y `{app}` como Path, con `uninsdeletekey`; dejar que Inno Setup cree la entrada de Aplicaciones instaladas con icono `{app}\omowser.exe`, versión, editor y desinstalador.
  - `[Run]`: casilla opcional al final del instalador con el texto `Ejecutar Omowser` (`Description: "Ejecutar Omowser"; Flags: nowait postinstall skipifsilent`, marcada por defecto y desmarcable); sin autoarranque con Windows.
  - Detección de WebView2 en `[Code]`: consultar la clave `...\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}` y comprobar que `pv` existe, no está vacío y no es `0.0.0.0`, en `HKLM` 64 bits (`HKLM64`), `HKLM` 32 bits (`HKLM32`, cubre `WOW6432Node`) y `HKCU` (ambas vistas si aplica), para evitar falsos "no instalado". Si falta, mostrar aviso en español con el enlace oficial de descarga de WebView2 Runtime y no continuar (sin descargar ni empaquetar nada).
  - Desinstalación sin residuos: párrafo `[UninstallDelete]` con `Type: filesandordirs; Name: "{app}"` además de los archivos registrados, para eliminar siempre ejecutable, marca, accesos directos, `App Paths`, entrada de Aplicaciones instaladas y la carpeta `Programs\Omowser` sin dejar carpetas residuales.
  - Datos al desinstalar (Pascal en `[Code]` solo para el aviso; la marca se sigue instalando desde `[Files]`): preguntar en español si borrar también los datos de `%LOCALAPPDATA%\Omowser` (incluido el perfil WebView2), con **No** (conservar) como opción por defecto. Si se responde Sí, tras eliminar el programa borrar recursivamente `{localappdata}\Omowser` completo (`DelTree(..., True, True, True)`); si quedara algún archivo bloqueado, reintentar/al advertir para que no quede nada. Si se responde No, conservar todos los datos para una reinstalación posterior.
- [x] Crear `scripts/build-installer.ps1` (PowerShell compatible con Windows PowerShell 5.1 y CI): leer la versión de `Cargo.toml` una sola vez con `cargo metadata --no-deps` (sin repetir la versión en el script), ejecutar `cargo build --release`, localizar `ISCC.exe` (PATH y rutas estándar de Inno Setup 6; hoy está preinstalado en `windows-latest`), compilar con `/DAppVersion=<versión>` y salida en `dist\`, verificar que se generó `dist\Omowser-Setup-<versión>.exe`, calcular y mostrar el SHA-256 y devolver código de error si falla cualquier paso. No asumir que Inno Setup está instalado en el equipo local.
- [x] Documentar que para generar el instalador en local hay que instalar Inno Setup 6 (por ejemplo con `winget` o el instalador oficial); no instalar herramientas globales sin avisar al usuario.

### 4. Workflow de release (`.github/workflows/release.yml`)
- [x] Crear `.github/workflows/release.yml`:
  - Disparadores: `push` de tags `v*` y `workflow_dispatch` (para probar la compilación del instalador sin crear release). Permisos mínimos arriba (`contents: read`) y `permissions: contents: write` **solo** en el job que publica.
  - Job de compilación (`windows-latest`): derivar la versión de `Cargo.toml` una vez; en `push` de tag comprobar que el tag es exactamente `v<versión de Cargo.toml>` y fallar con mensaje claro si no coincide (en `workflow_dispatch` no se exige tag). Ejecutar `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` y `scripts/build-installer.ps1`.
  - Inno Setup: usar el InnoSetup 6.7.1 preinstalado en `windows-latest`; si `ISCC.exe` no se encontrara en el runner, instalarlo como respaldo con `choco install innosetup -y --no-progress` (hoy no es necesario).
  - Subir el instalador y su SHA-256 como artefactos del workflow (acciones oficiales de GitHub; sin acciones de terceros), de modo que en `workflow_dispatch` se pueda descargar y probar el instalador sin publicar nada.
  - Job de publicación (solo en tags `v*`, con `needs` del job de compilación y `permissions: contents: write`): descargar el artefacto y crear el release **en borrador** con `gh release create "$TAG" "Omowser-Setup-<versión>.exe" --draft --title "Omowser <versión>" --notes-file ...` usando `gh` (ya incluido en el runner) con `GH_TOKEN`. Las notas incluyen el SHA-256 del instalador (y el aviso de SmartScreen/WebView2). En `workflow_dispatch` este job no se ejecuta.
  - No subir ZIP portable ni carpetas `target/`/`dist/`; no cambiar la visibilidad del repo ni crear/pushear tags desde este trabajo.
- [x] Mantener `.github/workflows/ci.yml` como está (fmt, clippy, test, build release); el nuevo `build.rs` debe compilar también en CI sin Inno Setup.
- [x] Documentar en `README.md` al cierre el flujo de publicación: `git push --tags` dispara el workflow, el release queda en borrador para revisión/publicación manual, y `workflow_dispatch` sirve para probar el instalador sin riesgo.

### 5. Verificación automática y orden sugerido
- [x] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` y `cargo run --release` en verde (ejecutar `run --release` solo para comprobar arranque, sin dejar procesos abiertos).
- [x] Construir el instalador de prueba con `scripts/build-installer.ps1` y comprobar con PowerShell que el ejecutable y el instalador tienen versión `1.4.0`, editor `elpedrito95`, icono, manifiesto (`asInvoker`, `supportedOS`) y que el SHA-256 coincide con el mostrado.
- [ ] Orden sugerido:
  1. Recursos/icono/manifiesto, icono de ventana con `from_resource` y AUMID.
  2. Detección de modo instalado y resolución pura de rutas con tests.
  3. Script de Inno Setup (incluidos `CloseApplications`/`RestartApplications`, detección WebView2, desinstalación y aviso de datos) y script de empaquetado; instalador de prueba local.
  4. Workflow de release y documentación de compilación.
  5. Prueba manual del usuario, mediciones, documentación y cierre.

### 6. Verificación manual del usuario (antes de commit/tag)
- [x] El instalador se ejecuta sin UAC, está en español y no requiere administrador; si WebView2 falta muestra el aviso con enlace oficial, y en un equipo con WebView2 instalado (HKLM/HKCU) no da un falso "no instalado".
- [x] Instalación por usuario en `%LOCALAPPDATA%\Programs\Omowser`; el acceso directo «Omowser» aparece en el menú Inicio y en el buscador de aplicaciones de Windows con el icono correcto.
- [x] El acceso directo al escritorio es opcional y está desmarcado por defecto; si se marca, se crea y el desinstalador lo elimina.
- [x] `Win+R` → `omowser` abre la app.
- [x] El icono se ve en el ejecutable, instalador, acceso directo, ventana, barra de tareas y Aplicaciones instaladas; las Propiedades muestran `Omowser`, `elpedrito95` y versión `1.4.0`. La ventana y la barra de tareas usan el icono del recurso embebido (sin RGBA extra en el binario).
- [x] AUMID idéntico: el acceso directo tiene `AppUserModelID` `elpedrito95.Omowser` y, al abrir/anclar desde el acceso directo, la ventana se agrupa en la barra de tareas con el icono y nombre de Omowser (no como una instancia genérica aparte).
- [x] Instalado, todos los datos (marcadores, `config.txt`, `blocklist.txt`, `home.html`, perfil `WebView2`) se guardan solo en `%LOCALAPPDATA%\Omowser` y no en `%LOCALAPPDATA%\Programs\Omowser`; `Ctrl+D`, cambio de buscador, blocklist y edición de inicio persisten tras reiniciar.
- [x] Modo instalado ignora archivos/perfiles junto al exe: con `bookmarks.txt`, `config.txt`, `blocklist.txt`, `home.html` y un `WebView2`/`omowser.exe.WebView2` de prueba en `%LOCALAPPDATA%\Programs\Omowser`, la app no los usa y sigue trabajando solo con `%LOCALAPPDATA%\Omowser`.
- [x] Ejecutar `target\release\omowser.exe` sin instalar mantiene el comportamiento portable (datos junto al `.exe`, perfil legado si existe).
- [x] Al final de la instalación aparece la casilla opcional `Ejecutar Omowser` (marcada por defecto): si se deja marcada, Omowser se abre al terminar; si se desmarca, no se abre; sin autoarranque con Windows.
- [x] Reinstalar/actualizar encima con Omowser abierto: el instalador lo cierra, reemplaza el ejecutable, conserva datos, no lo reabre automáticamente (`RestartApplications=no`) y no duplica la entrada de Aplicaciones instaladas.
- [x] Desinstalar desde Configuración conservando datos (opción por defecto No): elimina programa, marca, accesos directos, `App Paths`, entrada de Aplicaciones instaladas y no deja carpeta residual en `%LOCALAPPDATA%\Programs\Omowser`; `%LOCALAPPDATA%\Omowser` sigue ahí y al reinstalar los datos persisten.
- [x] Desinstalar desde Configuración borrando datos (responder Sí): además de lo anterior, no queda nada en `%LOCALAPPDATA%\Omowser` (ni marcadores, ni configuración, ni perfil WebView2).
- [x] Ejecutar el instalador sin firma muestra el aviso de SmartScreen esperado; se documenta cómo continuar.
- [x] En el Administrador de tareas, `omowser.exe` aparece como Omowser con su icono; los procesos WebView2 siguen como «Administrador de WebView2» aparte (limitación conocida, no es un fallo de la implementación).
- [x] Sin regresiones funcionales: pestañas, página de inicio, selector de buscador, marcadores, bloqueador, hibernación y ayuda `F1`.
- [ ] Tras el push del tag (cuando el repo sea público): verificar que el workflow publica `Omowser-Setup-1.4.0.exe` como borrador con el SHA-256 correcto; revisarlo y publicarlo desde GitHub. Probar también `workflow_dispatch` sin que cree release.

### 7. Documentación, mediciones y cierre
- [x] Al cerrar, actualizar `STATUS.md`: versión actual `1.4.0`, funciones de instalación/identidad/rutas, archivos y herramientas de compilación, workflow de release, tests y limitación conocida del Administrador de tareas; dejar la versión planificada vacía. (Preparado con 1.4.0 como versión en desarrollo pendiente de prueba manual; el paso a «versión actual» se completa tras la confirmación del usuario.)
- [x] Actualizar `docs/consumo-recursos.md`: delta de `target\release\omowser.exe` frente a `570.880 bytes` de 1.3.0 (se espera unos pocos KB más por el icono y los recursos), tamaño de `Omowser-Setup-1.4.0.exe`, consumo en ejecución (Working Set, Private Bytes, procesos y CPU) y recuento de tests.
- [x] Actualizar `README.md` al cierre: descarga e instalación desde GitHub Releases, requisitos, SmartScreen, menú Inicio/buscador, `Win+R`, rutas de datos instalado/portable, nota de migración manual desde 1.3.0 a `%LOCALAPPDATA%\Omowser`, actualización manual, reinstalación con la app abierta, desinstalación conservando o borrando datos, compilación y generación del instalador, flujo del workflow de release y `workflow_dispatch`, y limitación conocida de WebView2 en el Administrador de tareas.
- [x] Marcar las tareas completadas en este plan solo cuando estén implementadas y probadas.
- [x] Al cerrar, solo tras la confirmación explícita del usuario: confirmar `Cargo.toml`/`Cargo.lock` en `1.4.0`, actualizar `STATUS.md`, `README.md`, `PLAN.md` y `docs/consumo-recursos.md`, hacer commit, crear el tag `v1.4.0` y ejecutar `git push && git push --tags`. El release de GitHub se genera en borrador con el workflow al pushear el tag y el usuario lo revisa y publica.
- [ ] **Fuera de alcance:** registro como navegador predeterminado, argumentos de URL, asociaciones de archivos, autoactualización, firma Authenticode, ZIP portable oficial, cambio de visibilidad del repo, migración automática desde 1.3.0 y unificación real de los procesos WebView2 bajo Omowser.
