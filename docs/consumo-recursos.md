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

## Observaciones

- La etapa 2 no incrementó el consumo de forma medible: las diferencias están dentro de la variación normal entre corridas (caché de WebView2, red y carga del sistema).
- El proceso propio `omowser` ocupa aproximadamente 21 MB de Working Set y 3,4 MB de Private Bytes; el resto corresponde a los procesos de WebView2.
- La línea base de CPU del sistema varió entre corridas (21 % vs 10,4 %), por lo que la comparación más estable es el CPU absoluto de la app y no el porcentaje del sistema.
- La RAM libre del sistema no es directamente comparable entre etapas porque otras aplicaciones también cambiaron su uso; se registra como contexto.
- Próximas etapas: agregar una nueva sección a este archivo con el mismo formato.
