use tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    event_loop::EventLoop,
    window::{Window, WindowBuilder},
};
use wry::{WebView, WebViewBuilder, WebViewBuilderExtWindows};

const START_URL: &str = "https://duckduckgo.com";

const OVERLAY_SCRIPT: &str = r##"
(function () {
  if (window.top !== window) {
    // En iframes, reenviar los atajos al frame principal.
    window.addEventListener("keydown", function (event) {
      const ctrl = event.ctrlKey || event.metaKey;
      const code = event.code;
      const key = event.key;
      let action = null;

      if (ctrl && !event.altKey && !event.shiftKey &&
          (code === "KeyL" || key === "l" || key === "L")) {
        action = "url";
      } else if (event.altKey && !ctrl && (code === "ArrowLeft" || key === "ArrowLeft")) {
        action = "back";
      } else if (event.altKey && !ctrl && (code === "ArrowRight" || key === "ArrowRight")) {
        action = "forward";
      } else if (ctrl && !event.altKey && !event.shiftKey &&
                 (code === "KeyR" || key === "r" || key === "R")) {
        action = "reload";
      }

      if (action) {
        event.preventDefault();
        event.stopImmediatePropagation();
        try {
          window.top.postMessage({ __omowserShortcut: action }, "*");
        } catch (e) {}
      }
    }, true);
    return;
  }

  if (window.__omowserOverlayInstalled) return;
  window.__omowserOverlayInstalled = true;

  const SEARCH_URL = "https://duckduckgo.com/?q=";

  let host = null;
  let input = null;
  let open = false;
  let pendingShow = false;

  function ensureUi() {
    if (host) return true;

    const root = document.documentElement || document.head || document.body;
    if (!root) return false;

    host = document.createElement("div");
    host.id = "__omowser_url_overlay__";
    host.style.cssText = [
      "position:fixed",
      "top:12px",
      "left:50%",
      "transform:translateX(-50%)",
      "width:min(680px, calc(100vw - 24px))",
      "z-index:2147483647",
      "display:none"
    ].join(";");
    root.appendChild(host);

    const shadow = host.attachShadow({ mode: "closed" });

    const style = document.createElement("style");
    style.textContent = [
      ".box {",
      "  display:flex;",
      "  align-items:center;",
      "  gap:8px;",
      "  padding:8px 12px;",
      "  background:rgba(28,28,30,0.97);",
      "  border:1px solid rgba(255,255,255,0.22);",
      "  border-radius:10px;",
      "  box-shadow:0 8px 28px rgba(0,0,0,0.45);",
      "  backdrop-filter:blur(10px);",
      "}",
      ".icon {",
      "  color:#9aa0a6;",
      "  font-size:15px;",
      "  line-height:1;",
      "  user-select:none;",
      "}",
      "input {",
      "  flex:1;",
      "  min-width:0;",
      "  border:0;",
      "  outline:0;",
      "  background:transparent;",
      "  color:#f5f5f5;",
      "  font:15px/1.4 system-ui, -apple-system, 'Segoe UI', sans-serif;",
      "  caret-color:#8ab4f8;",
      "}",
      "input::placeholder { color:#9aa0a6; }"
    ].join("\n");

    const box = document.createElement("div");
    box.className = "box";

    const icon = document.createElement("span");
    icon.className = "icon";
    icon.textContent = "\u2315";

    input = document.createElement("input");
    input.type = "text";
    input.placeholder = "Buscar en DuckDuckGo o escribir una URL";
    input.spellcheck = false;
    input.autocomplete = "off";
    input.setAttribute("aria-label", "URL o búsqueda");

    input.addEventListener("keydown", function (event) {
      if (event.key === "Enter") {
        event.preventDefault();
        event.stopPropagation();
        go(input.value);
      } else if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        hide();
      }
    }, true);

    box.appendChild(icon);
    box.appendChild(input);
    shadow.appendChild(style);
    shadow.appendChild(box);

    return true;
  }

  function show() {
    if (!open) {
      if (!ensureUi()) {
        pendingShow = true;
        if (document.readyState === "loading") {
          document.addEventListener("DOMContentLoaded", function () {
            if (pendingShow) {
              pendingShow = false;
              show();
            }
          }, { once: true });
        }
        return;
      }
    }

    open = true;
    host.style.display = "block";
    input.value =
      location.protocol === "http:" || location.protocol === "https:"
        ? location.href
        : "";
    input.focus();
    input.select();
  }

  function hide() {
    if (!open) return;
    open = false;
    pendingShow = false;
    host.style.display = "none";
    input.value = "";
    input.blur();
  }

  function go(raw) {
    const value = raw.trim();
    if (!value) {
      hide();
      return;
    }

    const target = /^https?:\/\//i.test(value)
      ? value
      : SEARCH_URL + encodeURIComponent(value);

    hide();
    window.location.href = target;
  }

  function runShortcut(action) {
    if (action === "url") {
      if (open) {
        input.focus();
        input.select();
      } else {
        show();
      }
      return;
    }

    if (action === "back") {
      hide();
      history.back();
      return;
    }

    if (action === "forward") {
      hide();
      history.forward();
      return;
    }

    if (action === "reload") {
      hide();
      location.reload();
    }
  }

  window.addEventListener("keydown", function (event) {
    const ctrl = event.ctrlKey || event.metaKey;
    const code = event.code;
    const key = event.key;
    let action = null;

    if (ctrl && !event.altKey && !event.shiftKey &&
        (code === "KeyL" || key === "l" || key === "L")) {
      action = "url";
    } else if (event.altKey && !ctrl && (code === "ArrowLeft" || key === "ArrowLeft")) {
      action = "back";
    } else if (event.altKey && !ctrl && (code === "ArrowRight" || key === "ArrowRight")) {
      action = "forward";
    } else if (ctrl && !event.altKey && !event.shiftKey &&
               (code === "KeyR" || key === "r" || key === "R")) {
      action = "reload";
    }

    if (action) {
      event.preventDefault();
      event.stopImmediatePropagation();
      runShortcut(action);
      return;
    }

    if (key === "Escape" && open) {
      event.preventDefault();
      event.stopImmediatePropagation();
      hide();
    }
  }, true);

  // Atajos reenviados desde iframes (ver rama window.top !== window).
  window.addEventListener("message", function (event) {
    const data = event.data;
    if (data && typeof data === "object" && data.__omowserShortcut) {
      runShortcut(data.__omowserShortcut);
    }
  });

  window.addEventListener("pointerdown", function (event) {
    if (open && host && !event.composedPath().includes(host)) {
      hide();
    }
  }, true);
})();
"##;

pub fn create(event_loop: &EventLoop<()>) -> wry::Result<(Window, WebView)> {
    let monitor = event_loop
        .primary_monitor()
        .expect("No se encontró un monitor primario");
    let screen = monitor.size();
    let origin = monitor.position();

    // Objetivo: tamaño exterior = 80 % del monitor primario.
    let target_width = (f64::from(screen.width) * 0.8).round() as u32;
    let target_height = (f64::from(screen.height) * 0.8).round() as u32;

    let window = WindowBuilder::new()
        .with_title("Omowser")
        .with_inner_size(PhysicalSize::new(target_width, target_height))
        .with_visible(false)
        .build(event_loop)
        .expect("No se pudo crear la ventana nativa");

    // Descontar bordes y barra de título para que el tamaño exterior
    // sea exactamente el 80 % de la pantalla.
    let outer = window.outer_size();
    let inner = window.inner_size();
    let frame_width = outer.width.saturating_sub(inner.width);
    let frame_height = outer.height.saturating_sub(inner.height);

    window.set_inner_size(PhysicalSize::new(
        target_width.saturating_sub(frame_width),
        target_height.saturating_sub(frame_height),
    ));

    // Centrar la ventana en el monitor primario.
    let outer = window.outer_size();
    let x = origin.x + ((screen.width.saturating_sub(outer.width)) / 2) as i32;
    let y = origin.y + ((screen.height.saturating_sub(outer.height)) / 2) as i32;
    window.set_outer_position(PhysicalPosition::new(x, y));

    // Un único WebView2 con DuckDuckGo y el overlay de navegación.
    let webview = WebViewBuilder::new()
        .with_url(START_URL)
        .with_background_color((255, 255, 255, 255))
        .with_focused(true)
        .with_default_context_menus(false)
        .with_browser_accelerator_keys(false)
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_initialization_script(OVERLAY_SCRIPT)
        .build(&window)
        .expect("No se pudo crear el WebView2");

    window.set_visible(true);
    window.set_focus();

    Ok((window, webview))
}
