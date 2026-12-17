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
