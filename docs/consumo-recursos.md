# Registro de consumo de recursos — Omowser

Este archivo registra el consumo de recursos del PC al finalizar cada etapa del proyecto.

## Equipo y metodología

- **Equipo:** AMD Ryzen 5 2400G (8 procesadores lógicos), 8 GB de RAM, pantalla 1920x1080.
- **Sistema:** Windows 11 Pro (10.0.26300).
- **Build medido:** `target\debug\omowser.exe`.
- **Escenario:** app abierta con `https://duckduckgo.com` cargado, sin interacción, overlay cerrado.
- **Medición:** se esperan 12 s desde que aparece la ventana y se muestrea durante 15 s, una vez por segundo.
- **Alcance:** proceso `omowser` más todos sus procesos descendientes de WebView2 (`msedgewebview2.exe`).
- **Memoria:** Working Set (RAM física residente) y Private Bytes (memoria privada comprometida).
- **CPU:** promedio del intervalo. `% total` es sobre los 8 procesadores lógicos; `% de un núcleo` es sobre un solo núcleo.
- **Línea base:** CPU y RAM libres del sistema se miden antes de lanzar la app.

## Etapa 1 — Navegador inicial (tao + wry)

- **Fecha/hora:** 2026-12-16 19:07:40
- **Código:** ventana nativa al 80 %, sin barra de menú, un WebView2 con DuckDuckGo, sin atajos ni overlay.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,60 % |
| CPU app (% de un núcleo) | 4,82 % |
| CPU sistema línea base | 21,00 % |
| CPU sistema promedio durante muestra | 10,07 % |
| Working Set promedio (app + WebView2) | 421,9 MB |
| Working Set máximo | 430,2 MB |
| Private Bytes promedio | 242,1 MB |
| Private Bytes máximo | 246,9 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 20,9 MB |
| Private Bytes solo proceso `omowser` | 3,4 MB |
| Working Set WebView2 | 401,6 MB |
| Private Bytes WebView2 | 232,9 MB |
| RAM libre antes de lanzar | 2009,4 MB |
| RAM libre después de medir | 1904,2 MB |

## Etapa 2 — Refactor `main.rs` / `window.rs` + atajos y overlay

- **Fecha/hora:** 2026-12-16 19:17:12
- **Código:** lógica separada en `src/main.rs` y `src/window.rs`; overlay minimalista con `Ctrl+L`; `Alt+Left`, `Alt+Right` y `Ctrl+R`; aceleradores nativos de WebView2 desactivados y atajos manejados por script inyectado (incluye reenvío de atajos desde iframes).

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,35 % |
| CPU app (% de un núcleo) | 2,80 % |
| CPU sistema línea base | 10,40 % |
| CPU sistema promedio durante muestra | 14,73 % |
| Working Set promedio (app + WebView2) | 413,7 MB |
| Working Set máximo | 416,0 MB |
| Private Bytes promedio | 228,2 MB |
| Private Bytes máximo | 231,6 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 21,0 MB |
| Private Bytes solo proceso `omowser` | 3,4 MB |
| Working Set WebView2 | 394,2 MB |
| Private Bytes WebView2 | 220,6 MB |
| RAM libre antes de lanzar | 2401,7 MB |
| RAM libre después de medir | 2224,3 MB |

## Comparación etapa 1 → etapa 2

| Métrica | Etapa 1 | Etapa 2 | Diferencia |
|---|---:|---:|---:|
| CPU app (% total) | 0,60 % | 0,35 % | -0,25 pp |
| CPU app (% de un núcleo) | 4,82 % | 2,80 % | -2,02 pp |
| Working Set promedio | 421,9 MB | 413,7 MB | -8,2 MB |
| Working Set máximo | 430,2 MB | 416,0 MB | -14,2 MB |
| Private Bytes promedio | 242,1 MB | 228,2 MB | -13,9 MB |
| Private Bytes máximo | 246,9 MB | 231,6 MB | -15,3 MB |
| Procesos | 7 | 7 | 0 |
| Working Set solo `omowser` | 20,9 MB | 21,0 MB | +0,1 MB |
| Private Bytes solo `omowser` | 3,4 MB | 3,4 MB | 0,0 MB |
| Working Set WebView2 | 401,6 MB | 394,2 MB | -7,4 MB |
| Private Bytes WebView2 | 232,9 MB | 220,6 MB | -12,3 MB |

## Etapa 3 — Multi-pestaña con lazy loading

- **Fecha/hora:** 2026-12-16 20:10:22
- **Código:** lógica de pestañas en `src/tabs.rs` con un único `WebContext` compartido; `Ctrl+T`, `Ctrl+W`, `Ctrl+Tab` (y `Ctrl+Shift+Tab`); título `[índice/total] Título`; solo la pestaña activa tiene el WebView visible y el resto se oculta con `set_visible(false)`; el WebView de cada pestaña se crea recién al activarla.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,33 % |
| CPU app (% de un núcleo) | 2,60 % |
| CPU sistema línea base | 12,00 % |
| CPU sistema promedio durante muestra | 12,67 % |
| Working Set promedio (app + WebView2) | 412,6 MB |
| Working Set máximo | 412,8 MB |
| Private Bytes promedio | 244,0 MB |
| Private Bytes máximo | 245,3 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 21,0 MB |
| Private Bytes solo proceso `omowser` | 3,3 MB |
| Working Set WebView2 | 391,6 MB |
| Private Bytes WebView2 | 240,7 MB |
| RAM libre antes de lanzar | 2063,1 MB |
| RAM libre después de medir | 1874,1 MB |

### Escenario complementario: 3 pestañas con DuckDuckGo

- **Fecha/hora:** 2026-12-16 20:11:16
- **Código:** misma build, 3 pestañas abiertas con `Ctrl+T` y la tercera activa.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,61 % |
| CPU app (% de un núcleo) | 4,90 % |
| CPU sistema línea base | 9,00 % |
| CPU sistema promedio durante muestra | 12,67 % |
| Working Set promedio (app + WebView2) | 659,4 MB |
| Working Set máximo | 663,5 MB |
| Private Bytes promedio | 402,6 MB |
| Private Bytes máximo | 429,5 MB |
| Procesos (app + WebView2) | 9 |
| Working Set solo proceso `omowser` | 21,3 MB |
| Private Bytes solo proceso `omowser` | 3,5 MB |
| RAM libre antes de lanzar | 2125,4 MB |
| RAM libre después de medir | 1352,1 MB |

## Comparación etapa 2 → etapa 3

| Métrica | Etapa 2 | Etapa 3 | Diferencia |
|---|---:|---:|---:|
| CPU app (% total) | 0,35 % | 0,33 % | -0,02 pp |
| CPU app (% de un núcleo) | 2,80 % | 2,60 % | -0,20 pp |
| Working Set promedio | 413,7 MB | 412,6 MB | -1,1 MB |
| Working Set máximo | 416,0 MB | 412,8 MB | -3,2 MB |
| Private Bytes promedio | 228,2 MB | 244,0 MB | +15,8 MB |
| Private Bytes máximo | 231,6 MB | 245,3 MB | +13,7 MB |
| Procesos | 7 | 7 | 0 |
| Working Set solo `omowser` | 21,0 MB | 21,0 MB | 0,0 MB |
| Private Bytes solo `omowser` | 3,4 MB | 3,3 MB | -0,1 MB |
| Working Set WebView2 | 394,2 MB | 391,6 MB | -2,6 MB |
| Private Bytes WebView2 | 220,6 MB | 240,7 MB | +20,1 MB |

## Etapa 4 — Hibernación automática

- **Fecha/hora:** 2026-12-16 21:07:42
- **Código:** `src/tabs.rs` registra el último uso (`last_used`) de cada pestaña; si una pestaña en segundo plano supera 5 minutos de inactividad se destruye su `WebView` conservando URL y título en memoria y se recrea al reactivarla cargando esa URL; `src/main.rs` usa `ControlFlow::WaitUntil` con el próximo vencimiento (`StartCause::ResumeTimeReached`).
- **Escenario complementario:** 3 pestañas con DuckDuckGo abiertas con `Ctrl+T`; se vuelve a la pestaña 1 y se espera la hibernación de las pestañas 2 y 3 (detectada a los 300,6 s, `webviews=1`); luego se muestrea durante 15 s.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,49 % |
| CPU app (% de un núcleo) | 3,96 % |
| CPU sistema línea base | 3,67 % |
| CPU sistema promedio durante muestra | 40,00 % |
| Working Set promedio (app + WebView2) | 336,6 MB |
| Working Set máximo | 336,7 MB |
| Private Bytes promedio | 200,4 MB |
| Private Bytes máximo | 206,1 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 20,3 MB |
| Private Bytes solo proceso `omowser` | 3,4 MB |
| RAM libre antes de lanzar | 2218,5 MB |
| RAM libre después de medir | 2004,7 MB |

## Comparación etapa 3 → etapa 4 (escenario de 3 pestañas)

| Métrica | Etapa 3 (3 activas) | Etapa 4 (2 hibernadas) | Diferencia |
|---|---:|---:|---:|
| CPU app (% total) | 0,61 % | 0,49 % | -0,12 pp |
| CPU app (% de un núcleo) | 4,90 % | 3,96 % | -0,94 pp |
| Working Set promedio | 659,4 MB | 336,6 MB | -322,8 MB |
| Working Set máximo | 663,5 MB | 336,7 MB | -326,8 MB |
| Private Bytes promedio | 402,6 MB | 200,4 MB | -202,2 MB |
| Private Bytes máximo | 429,5 MB | 206,1 MB | -223,4 MB |
| Procesos | 9 | 7 | -2 |
| Working Set solo `omowser` | 21,3 MB | 20,3 MB | -1,0 MB |
| Private Bytes solo `omowser` | 3,5 MB | 3,4 MB | -0,1 MB |

## Etapa 5 — Bloqueador en red

- **Fecha/hora:** 2026-12-16 21:26:09
- **Código:** `src/blocker.rs` lee `blocklist.txt` de la carpeta del ejecutable hacia un `HashSet<String>`; en cada WebView2 instala `WebResourceRequested` (filtro `*`, todas las fuentes cuando el runtime soporta `ICoreWebView2_22`) y responde 403 a las peticiones cuyo host coincide con un dominio de la lista o un subdominio suyo. Si `blocklist.txt` no existe o está vacío no se instala el handler.
- **Escenario:** app abierta con `https://duckduckgo.com`, `target\debug\blocklist.txt` con 5 dominios de anuncios/rastreo (`doubleclick.net`, `googlesyndication.com`, `googleadservices.com`, `adservice.google.com`, `scorecardresearch.com`), sin interacción.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,49 % |
| CPU app (% de un núcleo) | 3,96 % |
| CPU sistema línea base | 29,00 % |
| CPU sistema promedio durante muestra | 8,00 % |
| Working Set promedio (app + WebView2) | 421,9 MB |
| Working Set máximo | 422,1 MB |
| Private Bytes promedio | 248,1 MB |
| Private Bytes máximo | 252,9 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 21,5 MB |
| Private Bytes solo proceso `omowser` | 3,4 MB |
| RAM libre antes de lanzar | 1501,7 MB |
| RAM libre después de medir | 1492,0 MB |

## Etapa 6 — Persistencia de marcadores y optimización final

- **Fecha/hora:** 2026-12-16 21:57:20
- **Código:** `src/storage.rs` carga y persiste marcadores en `bookmarks.txt` junto al ejecutable con formato `URL | Título`; `Ctrl+D` guarda la página actual vía IPC y `Ctrl+L` + `:b` muestra la lista de marcadores en el overlay (flechas, `Enter`, `Escape` y clic). `Cargo.toml` configura `[profile.release]` con `opt-level = "z"`, `lto = true` y `strip = true`.
- **Escenario:** build `target\debug\omowser.exe`, app abierta con `https://duckduckgo.com`, sin interacción, con `target\debug\bookmarks.txt` de 2 entradas cargado al inicio.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,57 % |
| CPU app (% de un núcleo) | 4,58 % |
| CPU sistema línea base | 17,33 % |
| CPU sistema promedio durante muestra | 20,00 % |
| Working Set promedio (app + WebView2) | 416,0 MB |
| Working Set máximo | 416,2 MB |
| Private Bytes promedio | 247,0 MB |
| Private Bytes máximo | 248,7 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 21,2 MB |
| Private Bytes solo proceso `omowser` | 3,3 MB |
| RAM libre antes de lanzar | 2042,4 MB |
| RAM libre después de medir | 1904,6 MB |

- **Tamaño de ejecutables:** `target\release\omowser.exe` con el nuevo perfil: 676.864 bytes (0,65 MB); `target\debug\omowser.exe`: 2.275.328 bytes (2,17 MB).

## Etapa 7 — Cierre de v1: robustez, optimizaciones y documentación

- **Fecha/hora:** 2026-12-16 22:45:34
- **Código:** IPC nativo validado por pestaña activa y URL de documento (`same_document`), persistencia atómica de marcadores con backup/recuperación y deduplicado canónico, aviso emergente de 2 s (`window.__omowserToast`), overlay compatible con CSP mediante `CSSStyleSheet`/`adoptedStyleSheets`, hibernación consciente de audio (`ICoreWebView2_8::IsDocumentPlayingAudio`) y configurable por `config.txt`, rutas de datos con fallback `%LOCALAPPDATA%\Omowser`, recarga de `blocklist.txt` al crear pestaña, y perfil release con `panic = "abort"` y `codegen-units = 1`.
- **Escenario:** build `target\release\omowser.exe`, app abierta con `https://duckduckgo.com`, sin interacción, con `target\release\bookmarks.txt` de 2 entradas y `target\release\blocklist.txt` de 5 dominios cargados al inicio, usando el perfil portable existente.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,48 % |
| CPU app (% de un núcleo) | 3,86 % |
| CPU sistema línea base | 3,00 % |
| CPU sistema promedio durante muestra | 9,67 % |
| Working Set promedio (app + WebView2) | 418,3 MB |
| Working Set máximo | 426,1 MB |
| Private Bytes promedio | 233,0 MB |
| Private Bytes máximo | 239,9 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 20,1 MB |
| Private Bytes solo proceso `omowser` | 3,4 MB |
| RAM libre antes de lanzar | 2445,1 MB |
| RAM libre después de medir | 2184,0 MB |

- **Tamaño de ejecutables:** `target\release\omowser.exe` final: 519.168 bytes (0,50 MB). Con el mismo código y el perfil release anterior (`opt-level = "z"`, `lto = true`, `strip = true` sin `panic = "abort"` ni `codegen-units = 1`) medía 706.560 bytes; agregar `panic = "abort"` y `codegen-units = 1` redujo ~26,5 % el ejecutable.

## Versión 1.1.0 — Eliminar y fijar marcadores

- **Fecha/hora:** 2026-12-17 16:20:40
- **Código:** menú de marcador en el overlay (`→` sobre la entrada seleccionada) con `Eliminar bookmark` (confirmación con `Cancelar` por defecto) y `Fijar bookmark`/`Desfijar bookmark`; persistencia del estado fijado con `# omowser:pinned` en `bookmarks.txt` (compatible con archivos v1.0); fijados primero y último fijado arriba; IPC validado para `bookmark-delete` y `bookmark-pin` con respuesta nativa de lista/selección/aviso y rollback en memoria ante fallo de escritura.
- **Escenario:** build `target\release\omowser.exe`, app abierta con `https://duckduckgo.com`, sin interacción, con `target\release\bookmarks.txt` de 2 entradas (1 fijada) y la `blocklist.txt` existente cargados al inicio, usando el perfil portable existente.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,32 % |
| CPU app (% de un núcleo) | 2,54 % |
| CPU sistema línea base | 28,00 % |
| CPU sistema promedio durante muestra | 17,87 % |
| Working Set promedio (app + WebView2) | 418,5 MB |
| Working Set máximo | 421,7 MB |
| Private Bytes promedio | 241,9 MB |
| Private Bytes máximo | 243,8 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 20,2 MB |
| Private Bytes solo proceso `omowser` | 3,4 MB |
| RAM libre antes de lanzar | 1829,9 MB |
| RAM libre después de medir | 1644,7 MB |

- **Tamaño de ejecutables:** `target\release\omowser.exe`: 537.088 bytes (0,51 MB), +17.920 bytes (+3,5 %) respecto de los 519.168 bytes de la v1.0.

## Versión 1.2.0 — Página de inicio local y buscador configurable

- **Fecha/hora:** 2026-12-17 18:34:18
- **Código:** página de inicio local editable `home.html` (`src/home.rs` + plantilla embebida `assets/home.html`) para cada pestaña nueva, sin peticiones de red al cargar; buscador configurable en `config.txt` (`search_engine=<id>`, allowlist en `src/config.rs`, DuckDuckGo Lite por defecto) compartido entre la página de inicio y el overlay `Ctrl+L`; barra del overlay fijada como buscador principal del inicio, con `:b` directo a marcadores, `Escape`/clic fuera solo quitan el foco y selector `Buscador:` con `Tab` + `↑`/`↓` en ciclo; IPC validado `search-config`/`search-engine` y handler WebView2 para mensajes con `source` `file:`.
- **Escenario:** build `target\release\omowser.exe`, app abierta en la página de inicio local (`file:///.../target/release/home.html`), sin interacción, con `target\release\bookmarks.txt` de 1 entrada y `blocklist.txt` existente cargados al inicio, usando el perfil portable existente.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,13 % |
| CPU app (% de un núcleo) | 1,01 % |
| Working Set promedio (app + WebView2) | 346,3 MB |
| Working Set máximo | 350,6 MB |
| Private Bytes promedio | 156,6 MB |
| Private Bytes máximo | 157,3 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 20,1 MB |
| Private Bytes solo proceso `omowser` | 3,3 MB |

- **Tamaño de ejecutables:** `target\release\omowser.exe`: 557.568 bytes (0,54 MB), +20.480 bytes (+3,8 %) respecto de los 537.088 bytes de la v1.1.0 por la página de inicio local, la configuración de buscadores y el manejo IPC de `file:`.

## Versión 1.3.0 — Ayuda de atajos de teclado con F1

- **Fecha/hora:** 2026-12-17 20:10:30
- **Código:** ayuda `F1` inyectada en el `SCRIPT` de `src/tabs.rs` (shadow root cerrado, cinco secciones, fondo con `backdrop-filter:blur(6px)`, cierre con `X`/clic en el fondo/`Esc`/`F1`/atajos, bloqueo de teclado y rueda, foco atrapado y coordinación con el overlay `Ctrl+L`) y pista `F1 · Atajos de teclado` en la página de inicio. Sin IPC, procesos ni WebViews nuevos.
- **Escenario:** build `target\release\omowser.exe`, app abierta en la página de inicio local, sin interacción, con `bookmarks.txt` y `blocklist.txt` existentes y el perfil portable existente. Se mide con la ayuda cerrada y luego abierta con `F1`.

| Métrica | Ayuda cerrada | Ayuda abierta |
|---|---:|---:|
| CPU app (% total, 8 lógicos) | 0,02 % | 0,04 % |
| CPU app (% de un núcleo) | 0,13 % | 0,31 % |
| Working Set promedio (app + WebView2) | 340,1 MB | 354,9 MB |
| Working Set máximo | 348,7 MB | 354,9 MB |
| Private Bytes promedio | 155,2 MB | 185,4 MB |
| Private Bytes máximo | 156,0 MB | 204,4 MB |
| Procesos (app + WebView2) | 7 | 7 |
| Working Set solo proceso `omowser` | 20,1 MB | 20,1 MB |
| Private Bytes solo proceso `omowser` | 3,3 MB | 3,3 MB |
| Working Set WebView2 | 328,6 MB | 334,7 MB |
| Private Bytes WebView2 | 152,7 MB | 179,3 MB |

- **Tamaño de ejecutables:** `target\release\omowser.exe`: 570.880 bytes (0,54 MB), +13.312 bytes (+2,4 %) respecto de los 557.568 bytes de la v1.2.0 por el CSS/secciones de la ayuda, la coordinación de teclado/foco y la pista del inicio.

## Versión 1.4.0 — Instalador de Windows e identidad de aplicación

- **Fecha/hora:** 2026-12-20 16:45:00
- **Código:** icono multi-resolución y manifiesto incrustados con `winresource` (`build.rs`, `assets/omowser.ico`, `assets/omowser.manifest`), icono de ventana desde el recurso embebido (`IconExtWindows::from_resource`), AUMID `elpedrito95.Omowser`, resolución pura de rutas en modo instalado (`installed.marker` → solo `%LOCALAPPDATA%\Omowser`) frente a portable, instalador Inno Setup 6 (`installer/omowser.iss`), script `scripts/build-installer.ps1` y workflow de release en borrador (`.github/workflows/release.yml`). Sin dependencias de runtime nuevas.
- **Escenario:** build `target\release\omowser.exe` en modo portable, app abierta en la página de inicio local, sin interacción, con `bookmarks.txt` y `blocklist.txt` existentes y el perfil portable existente; medición sobre el árbol de procesos de Omowser (app + WebView2) durante 15 muestras de 1 s.

| Métrica | Valor |
|---|---:|
| CPU app (% total, 8 lógicos) | 0,01 % |
| CPU app (% de un núcleo) | ~0,08 % |
| Working Set promedio (app + WebView2) | 335,3 MB |
| Working Set máximo | 336,5 MB |
| Private Bytes promedio | 154,0 MB |
| Private Bytes máximo | 154,4 MB |
| Procesos (app + WebView2) | 7 |
| Working Set solo proceso `omowser` | 20,3 MB |
| Private Bytes solo proceso `omowser` | 3,4 MB |

- **Tamaño de ejecutables:** `target\release\omowser.exe`: 664.576 bytes (0,63 MB), +93.696 bytes (+16,4 %) respecto de los 570.880 bytes de la v1.3.0 por el icono multi-resolución definitivo (generado desde `Nuevo icono.jpeg`), el manifiesto, los recursos de versión y el código de rutas instalado/portable. Instalador de prueba `dist\Omowser-Setup-1.4.0.exe`: 2.502.185 bytes (~2,39 MiB), SHA-256 `a6d5b04e5a079ac00734d3bd788dffc39ca6eced23a373c67df4c85adba68071`.
- **Tests y verificación:** 45/45 tests en verde (incluye los tests de rutas instalado/portable), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo build --release` y `scripts/build-installer.ps1` en verde. Prueba manual del usuario confirmada; versión cerrada con el tag `v1.4.0`.

## Observaciones

- La etapa 2 no incrementó el consumo de forma medible: las diferencias están dentro de la variación normal entre corridas (caché de WebView2, red y carga del sistema).
- El proceso propio `omowser` ocupa aproximadamente 21 MB de Working Set y 3,4 MB de Private Bytes; el resto corresponde a los procesos de WebView2.
- La línea base de CPU del sistema varió entre corridas (21 % vs 10,4 %), por lo que la comparación más estable es el CPU absoluto de la app y no el porcentaje del sistema.
- La RAM libre del sistema no es directamente comparable entre etapas porque otras aplicaciones también cambiaron su uso; se registra como contexto.
- **Etapa 3:** con una sola pestaña el consumo es equivalente al de la etapa 2; el costo de las pestañas es exclusivamente de WebView2 (el proceso `omowser` sigue en ~21 MB / 3,3 MB con 1 o 3 pestañas).
- **Etapa 3:** cada pestaña adicional con DuckDuckGo cargado agrega ~123 MB de Working Set, ~80 MB de Private Bytes y un proceso renderer de WebView2 (7 procesos con 1 pestaña, 9 con 3).
- **Etapa 3:** las pestañas en segundo plano se ocultan con `SetIsVisible(false)` y WebView2 les aplica throttling, pero su memoria no se libera; eso queda para la hibernación de la etapa 4.
- **Etapa 3:** el Private Bytes total subió ~16 MB respecto de la etapa 2, dentro de la variación del perfil/caché de WebView2 entre corridas.
- **Etapa 4:** al hibernar las 2 pestañas en segundo plano (destruir su WebView2) la app vuelve a 7 procesos (un solo WebView activo) y baja a 336,6 MB de Working Set y 200,4 MB de Private Bytes frente a 659,4 MB y 402,6 MB con las 3 pestañas activas de la etapa 3 (-322,8 MB y -202,2 MB).
- **Etapa 4:** la hibernación la dispara el temporizador del bucle de eventos (`ControlFlow::WaitUntil`); en la prueba real las pestañas se destruyeron a los ~289 s y ~298 s del cambio (5 min desde el último uso de cada una) y al reactivarlas se recrearon cargando su URL original.
- **Etapa 4:** el CPU del sistema durante la muestra (40 %) fue anómalamente alto frente a la línea base (3,67 %), atribuible a otras aplicaciones del equipo; el CPU propio de la app fue 0,49 % del total.
- **Etapa 5:** el bloqueador no agrega procesos ni un aumento medible de memoria o CPU respecto de la etapa 3 con una pestaña (diferencias dentro de la variación entre corridas: 421,9 MB de Working Set y 248,1 MB de Private Bytes, con el proceso `omowser` en 21,5 MB / 3,4 MB).
- **Etapa 5:** sin `blocklist.txt` o con la lista vacía no se registra el handler de peticiones (overhead cero); con la lista cargada, las peticiones a dominios de la lista o subdominios se cortan con HTTP 403 antes de salir a la red (verificado con un servidor local que no recibió ninguna petición para recursos bloqueados: imagen, script, CSS, iframe, fetch y navegación directa).
- **Etapa 6:** los marcadores en memoria no agregan procesos ni un impacto medible (416,0 MB Working Set / 247,0 MB Private Bytes / 7 procesos / 0,57 % CPU total, dentro de la variación entre corridas); el archivo `bookmarks.txt` solo se reescribe al guardar o actualizar un marcador con `Ctrl+D`.
- **Etapa 6:** el perfil release (`opt-level = "z"`, `lto = true`, `strip = true`) deja el ejecutable en 676.864 bytes (0,65 MB), frente a 2.275.328 bytes (2,17 MB) del build debug.
- **Etapa 6:** verificado con servidor local que `Ctrl+D` guarda `URL | Título`, no duplica al repetir, persiste tras reiniciar, `:b` permite abrir con `Enter`/flechas y `Escape` cierra sin navegar; la lista vacía no navega ni cierra la app. Se repitió la prueba de bloqueador de Etapa 5 sin regresiones.
- **Etapa 7:** el consumo se mantiene dentro de la variación entre corridas (418,3 MB Working Set / 233,0 MB Private Bytes / 7 procesos / 0,48 % CPU total) y el proceso propio `omowser` sigue en ~20 MB / 3,4 MB; no hay procesos adicionales ni overhead medible por la validación IPC, la recarga de blocklist ni la consulta de audio (solo se ejecuta al vencer el timeout de hibernación).
- **Etapa 7:** el perfil release final queda en 519.168 bytes (0,50 MB), un 26,5 % menos que los 706.560 bytes del mismo código con el perfil release de la etapa 6.
- **Etapa 7:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (14/14) y `cargo build --release` en verde. Verificación manual realizada por el usuario; etapa cerrada con el tag `v0.7-etapa7`.
- **Versión 1.1.0:** el consumo se mantiene dentro de la variación entre corridas (418,5 MB Working Set / 241,9 MB Private Bytes / 7 procesos / 0,32 % CPU total) y el proceso propio `omowser` sigue en ~20 MB / 3,4 MB; no hay procesos adicionales ni overhead medible por el menú de marcadores, la confirmación de borrado ni las nuevas acciones IPC.
- **Versión 1.1.0:** el ejecutable release queda en 537.088 bytes (0,51 MB), +17.920 bytes (+3,5 %) respecto de la v1.0 por la lógica de fijado/eliminación, el menú del overlay y el parser IPC.
- **Versión 1.1.0:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (21/21) y `cargo build --release` en verde. Verificación manual realizada por el usuario; versión cerrada con el tag `v1.1.0`.
- **Versión 1.2.0:** el consumo baja respecto de la v1.1.0 (346,3 MB Working Set y 156,6 MB Private Bytes frente a 418,5 MB / 241,9 MB) porque el inicio local no descarga DuckDuckGo ni recursos de red; el proceso propio `omowser` sigue en ~20 MB / 3,3 MB y se mantienen 7 procesos.
- **Versión 1.2.0:** el ejecutable release queda en 557.568 bytes (0,54 MB), +20.480 bytes (+3,8 %) respecto de la v1.1.0.
- **Versión 1.2.0:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (37/37) y `cargo build --release` en verde. Verificación manual realizada por el usuario; versión cerrada con el tag `v1.2.0`.
- **Versión 1.3.0:** la ayuda es DOM dentro del WebView activo: con el cartel abierto no cambian los procesos (7) ni el proceso propio `omowser` (~20 MB / 3,3 MB); el aumento de Working Set (+14,8 MB) y Private Bytes (+30,2 MB) corresponde al shadow root con la tarjeta de secciones y al desenfoque del fondo del WebView2, y el CPU sigue por debajo del 0,1 % del total.
- **Versión 1.3.0:** el ejecutable release queda en 570.880 bytes (0,54 MB), +13.312 bytes (+2,4 %) respecto de la v1.2.0.
- **Versión 1.3.0:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (41/41) y `cargo build --release` en verde. Verificación manual realizada por el usuario; versión cerrada con el tag `v1.3.0`.
- **Versión 1.4.0:** el consumo en ejecución no cambia de forma medible respecto de la v1.3.0 (335,3 MB Working Set / 154,0 MB Private Bytes / 7 procesos / 0,01 % CPU total, proceso `omowser` en 20,3 MB / 3,4 MB): el icono, el manifiesto y el AUMID no agregan procesos ni WebViews, y el costo se limita a tamaño en disco.
- **Versión 1.4.0:** el ejecutable release queda en 664.576 bytes (0,63 MB), +93.696 bytes (+16,4 %) respecto de la v1.3.0; el instalador Inno Setup 6 queda en 2.502.185 bytes (~2,39 MiB) e incluye solo `omowser.exe` y la marca `installed.marker` (el WebView2 Runtime no se empaqueta). El icono definitivo se generó recortando el logo de `Nuevo icono.jpeg` y conserva la estructura ICO de 16/32/48 px en DIB y 256 px en PNG.
- **Versión 1.4.0:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (45/45) y `cargo build --release` en verde; prueba manual del usuario confirmada (instalación, accesos directos, `Win+R`, reinstalación y desinstalación); versión cerrada con el tag `v1.4.0`.
- **Fin de la hoja de ruta:** todas las etapas están implementadas; las próximas secciones, si las hay, se agregan a este archivo con el mismo formato.
