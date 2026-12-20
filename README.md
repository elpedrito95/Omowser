# Omowser

Navegador web ultraligero para Windows, escrito en Rust con `tao` y `wry` (WebView2). Sin Electron, Tauri ni frameworks web: consumo mínimo de RAM y CPU.

## Características principales

- **Pestañas múltiples** con carga diferida e hibernación automática de las pestañas inactivas (las que reproducen audio no se hibernan).
- **Navegación por teclado**: barra de URL/búsqueda, atrás/adelante, recargar y ayuda de atajos con `F1`.
- **Página de inicio local** editable, sin red ni recursos externos, con buscador configurable (DuckDuckGo Lite por defecto).
- **Marcadores** persistentes: guardar, actualizar, fijar y eliminar.
- **Bloqueador en red** mediante `blocklist.txt`, con recarga al abrir una pestaña nueva.
- **Instalador por usuario**, sin permisos de administrador, con desinstalación limpia.

## Descarga

Descarga el instalador oficial (`Omowser-Setup-<versión>.exe`) desde [GitHub Releases](https://github.com/elpedrito95/Omowser/releases).

El instalador no está firmado con un certificado de código, así que puede aparecer el aviso de SmartScreen «Windows protegió tu PC»: pulsa «Más información» y después «Ejecutar de todas formas».

## Requisitos

- Windows 10 u 11 (64 bits).
- Microsoft Edge WebView2 Runtime (preinstalado en Windows 11 y en la mayoría de Windows 10 actualizados). El instalador avisa con un enlace oficial si falta.
