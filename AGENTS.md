# AGENTS.md

- **Proyecto:** `Omowser`, navegador web ultraligero para Windows.
- **Stack obligatorio:** Rust usando exclusivamente `tao` (gestión de ventanas) y `wry` (envoltorio de WebView2).
- **Prohibido:** Tauri completo, Electron y frameworks web (React/Vue/HTML) para la interfaz.
- **Objetivo principal:** consumo mínimo de RAM y CPU.
- **Prueba:** verificar siempre compilación y rendimiento con `cargo run --release`.
- **Git/GitHub:**
  - Antes de cada commit, revisar `git status` para no subir archivos pesados.
  - Al cerrar cada versión que compile: actualizar `STATUS.md` y `docs/consumo-recursos.md`; hacer commit, crear el tag `v<versión>` (por ejemplo `v1.1.0`) y ejecutar `git push && git push --tags`.
  - `README.md` solo se actualiza al hacer el commit/push a GitHub del cierre de versión (si cambian atajos, archivos o configuración), no en cada paso intermedio.
  - El trabajo se identifica únicamente por número de versión (`1.1.0`, `1.2.0`, etc.), sin números de etapa. Las etapas 1–7 quedan solo como histórico hasta v1.0.
- **Archivos locales:** ignorar siempre en `.gitignore` `/target/`, `*.pdb`, `bookmarks.txt`, `config.txt`, `home.html` y archivos temporales.
- **Verificación del usuario:** antes de commitear o subir cambios, el usuario debe haber probado personalmente cada funcionalidad implementada (ej.: si se implementó el comando `x`, el usuario debe haber probado `x`). No cerrar la versión ni hacer push sin esa confirmación.
- **Trabajo:**
  - Implementar una sola versión por vez, respetando el alcance y el plan vigente de `PLAN.md`; no ampliar funcionalidades ni agregar dependencias nuevas sin confirmación del usuario.
  - Lo planificado en `PLAN.md` no se documenta como funcionamiento existente hasta estar implementado y probado.
  - Antes de pedir la prueba manual del usuario, ejecutar `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release` y verificar la ejecución con `cargo run --release`.
  - No avanzar a la siguiente versión sin confirmación del usuario.
  - Si hay errores de compilación, arreglarlos sin agregar dependencias innecesarias.
