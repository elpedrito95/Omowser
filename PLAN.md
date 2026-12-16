# PLAN.md — Hoja de ruta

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
