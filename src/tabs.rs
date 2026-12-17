use std::{
    fs,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};

use tao::{
    dpi::{PhysicalPosition, PhysicalSize},
    event_loop::EventLoopProxy,
    window::Window,
};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
use windows::core::{BOOL, Interface};
use wry::{Rect, WebContext, WebView, WebViewBuilder, WebViewBuilderExtWindows, WebViewExtWindows};

use crate::{
    blocker::Blocker,
    storage::{BookmarkEditOutcome, BookmarkOutcome, Storage, json_string},
};

const START_URL: &str = "https://duckduckgo.com";
const FALLBACK_TITLE: &str = "Nueva pestaña";
/// Tiempo de inactividad en segundo plano por defecto (config.txt lo puede cambiar).
const DEFAULT_HIBERNATION_SECS: u64 = 5 * 60;
const MAX_HIBERNATION_SECS: u64 = 365 * 24 * 60 * 60;

/// Acciones nativas que la página pide ejecutar al proceso principal.
/// El sufijo `Tab` es intencional: son acciones de pestañas.
#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shortcut {
    NewTab,
    CloseTab,
    NextTab,
    PreviousTab,
}

impl Shortcut {
    fn parse(raw: &str) -> Option<Self> {
        match raw.trim() {
            "new-tab" => Some(Self::NewTab),
            "close-tab" => Some(Self::CloseTab),
            "next-tab" => Some(Self::NextTab),
            "prev-tab" => Some(Self::PreviousTab),
            _ => None,
        }
    }
}

/// Acción del menú de marcadores ejecutada desde el overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkAction {
    Delete,
    SetPinned(bool),
}

#[derive(Debug, PartialEq, Eq)]
enum IpcMessage {
    Shortcut(Shortcut),
    Bookmark { url: String, title: String },
    Bookmarks,
    BookmarkAction { url: String, action: BookmarkAction },
}

fn parse_ipc_message(raw: &str) -> Option<IpcMessage> {
    if raw == "bookmarks" {
        return Some(IpcMessage::Bookmarks);
    }
    if let Some(rest) = raw.strip_prefix("bookmark\n") {
        let (url, title) = rest.split_once('\n').unwrap_or((rest, ""));
        return Some(IpcMessage::Bookmark {
            url: url.to_string(),
            title: title.to_string(),
        });
    }
    if let Some(url) = raw.strip_prefix("bookmark-delete\n") {
        if url.is_empty() || url.contains('\n') || url.contains('\r') {
            return None;
        }
        return Some(IpcMessage::BookmarkAction {
            url: url.to_string(),
            action: BookmarkAction::Delete,
        });
    }
    if let Some(rest) = raw.strip_prefix("bookmark-pin\n") {
        let (url, state) = rest.split_once('\n')?;
        if url.is_empty() || url.contains('\r') {
            return None;
        }
        let pinned = match state {
            "1" => true,
            "0" => false,
            _ => return None,
        };
        return Some(IpcMessage::BookmarkAction {
            url: url.to_string(),
            action: BookmarkAction::SetPinned(pinned),
        });
    }
    Shortcut::parse(raw).map(IpcMessage::Shortcut)
}

/// Eventos que los WebViews envían al bucle de eventos.
#[derive(Debug)]
pub enum Event {
    Shortcut {
        id: usize,
        source: String,
        shortcut: Shortcut,
    },
    Title {
        id: usize,
        title: String,
    },
    Bookmark {
        id: usize,
        source: String,
        url: String,
        title: String,
    },
    BookmarkAction {
        id: usize,
        source: String,
        url: String,
        action: BookmarkAction,
    },
    Bookmarks {
        id: usize,
        source: String,
    },
}

struct Tab {
    id: usize,
    url: String,
    title: String,
    webview: Option<WebView>,
    /// Último instante en que la pestaña estuvo activa (o fue creada).
    last_used: Instant,
}

pub struct Browser {
    window: Window,
    // Un único WebContext compartido por todas las pestañas.
    context: WebContext,
    blocker: Arc<Blocker>,
    blocklist_stamp: Option<(PathBuf, SystemTime)>,
    storage: Storage,
    proxy: EventLoopProxy<Event>,
    tabs: Vec<Tab>,
    active: usize,
    next_id: usize,
    hibernation_timeout: Duration,
}

impl Browser {
    pub fn new(window: Window, proxy: EventLoopProxy<Event>) -> Self {
        let mut browser = Self {
            window,
            context: WebContext::new(Some(crate::storage::profile_dir())),
            blocker: Arc::new(Blocker::load()),
            blocklist_stamp: crate::blocker::stamp(),
            storage: Storage::load(),
            proxy,
            tabs: Vec::new(),
            active: 0,
            next_id: 0,
            hibernation_timeout: load_hibernation_timeout(),
        };
        browser.open_tab();
        browser
    }

    /// Muestra la ventana cuando la primera pestaña ya está lista.
    pub fn show(&self) {
        self.window.set_visible(true);
        self.window.set_focus();
        // El WebView2 recién creado no recibe teclado hasta enfocarlo
        // después de mostrar la ventana.
        self.focus_active();
    }

    /// Devuelve el foco de teclado a la pestaña activa.
    pub fn focus_active(&self) {
        if let Some(webview) = self
            .tabs
            .get(self.active)
            .and_then(|tab| tab.webview.as_ref())
        {
            let _ = webview.focus();
        }
    }

    /// Ajusta el WebView activo al nuevo tamaño de la ventana.
    /// Los WebViews ocultos reciben sus bounds al activarse.
    pub fn resize(&mut self) {
        let bounds = self.bounds();
        if let Some(webview) = self
            .tabs
            .get(self.active)
            .and_then(|tab| tab.webview.as_ref())
        {
            let _ = webview.set_bounds(bounds);
        }
    }

    /// Procesa un evento de un WebView. Devuelve `false` para cerrar la app.
    pub fn handle(&mut self, event: Event) -> bool {
        match event {
            Event::Title { id, title } => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.title = title;
                }
                if self.tabs.get(self.active).map(|tab| tab.id) == Some(id) {
                    self.update_title();
                }
                true
            }
            Event::Shortcut {
                id,
                source,
                shortcut,
            } => {
                if self.active_document_matches(id, &source) {
                    return self.run(shortcut);
                }
                true
            }
            Event::Bookmark {
                id,
                source,
                url,
                title,
            } => {
                // Solo la pestaña activa, desde su documento principal y con la
                // URL enviada igual al documento actual.
                if !self.active_document_matches(id, &source) || !same_document(&url, &source) {
                    return true;
                }
                let message = match self.storage.add_bookmark(&url, &title) {
                    Ok(BookmarkOutcome::Added | BookmarkOutcome::Unchanged) => "Marcador guardado",
                    Ok(BookmarkOutcome::Updated) => "Marcador actualizado",
                    Ok(BookmarkOutcome::Rejected) => "No se pudo guardar el marcador",
                    Err(err) => {
                        eprintln!("No se pudo guardar el marcador: {err}");
                        "No se pudo guardar el marcador"
                    }
                };
                self.show_toast(id, message);
                true
            }
            Event::BookmarkAction {
                id,
                source,
                url,
                action,
            } => {
                if !self.active_document_matches(id, &source) {
                    return true;
                }
                let requested_url = url;
                let (ok, selected_url, message) = match action {
                    BookmarkAction::Delete => match self.storage.remove_bookmark(&requested_url) {
                        Ok(result) => {
                            let ok = result.outcome == BookmarkEditOutcome::Deleted;
                            let selected_url = if ok {
                                result.selected_url
                            } else {
                                Some(requested_url.clone())
                            };
                            let message = if ok {
                                "Marcador eliminado"
                            } else {
                                "No se pudo eliminar el marcador"
                            };
                            (ok, selected_url, message)
                        }
                        Err(err) => {
                            eprintln!("No se pudo eliminar el marcador: {err}");
                            (
                                false,
                                Some(requested_url.clone()),
                                "No se pudo eliminar el marcador",
                            )
                        }
                    },
                    BookmarkAction::SetPinned(pinned) => {
                        let error_message = if pinned {
                            "No se pudo fijar el marcador"
                        } else {
                            "No se pudo desfijar el marcador"
                        };
                        match self.storage.set_pinned(&requested_url, pinned) {
                            Ok(result) => match result.outcome {
                                BookmarkEditOutcome::Pinned
                                | BookmarkEditOutcome::Unpinned
                                | BookmarkEditOutcome::Unchanged => {
                                    let message = if pinned {
                                        "Marcador fijado"
                                    } else {
                                        "Marcador desfijado"
                                    };
                                    (true, result.selected_url, message)
                                }
                                _ => (false, Some(requested_url.clone()), error_message),
                            },
                            Err(err) => {
                                eprintln!("{error_message}: {err}");
                                (false, Some(requested_url.clone()), error_message)
                            }
                        }
                    }
                };
                self.send_bookmark_action_result(id, ok, selected_url.as_deref(), message);
                true
            }
            Event::Bookmarks { id, source } => {
                if !self.active_document_matches(id, &source) {
                    return true;
                }
                let script = format!(
                    "window.__omowserBookmarks && window.__omowserBookmarks({});",
                    self.storage.to_json()
                );
                let Some(webview) = self
                    .tabs
                    .get(self.active)
                    .and_then(|tab| tab.webview.as_ref())
                else {
                    return true;
                };
                if let Err(err) = webview.evaluate_script(&script) {
                    eprintln!("No se pudieron mostrar los marcadores: {err}");
                }
                true
            }
        }
    }

    /// `true` si `id` es la pestaña activa y `source` es la URL del documento
    /// principal de su WebView.
    fn active_document_matches(&self, id: usize, source: &str) -> bool {
        let Some(tab) = self.tabs.get(self.active) else {
            return false;
        };
        if tab.id != id {
            return false;
        }
        let Some(webview) = tab.webview.as_ref() else {
            return false;
        };
        match webview.url() {
            Ok(current) => same_document(source, &current),
            Err(_) => false,
        }
    }

    fn show_toast(&self, id: usize, message: &str) {
        let Some(webview) = self
            .tabs
            .iter()
            .find(|tab| tab.id == id)
            .and_then(|tab| tab.webview.as_ref())
        else {
            return;
        };
        let script = format!("window.__omowserToast && window.__omowserToast(\"{message}\");");
        if let Err(err) = webview.evaluate_script(&script) {
            eprintln!("No se pudo mostrar el aviso: {err}");
        }
    }

    fn send_bookmark_action_result(
        &self,
        id: usize,
        ok: bool,
        selected_url: Option<&str>,
        message: &str,
    ) {
        let Some(webview) = self
            .tabs
            .iter()
            .find(|tab| tab.id == id)
            .and_then(|tab| tab.webview.as_ref())
        else {
            return;
        };
        let script = format!(
            "window.__omowserBookmarkResult && window.__omowserBookmarkResult({}, {}, {}, {});",
            self.storage.to_json(),
            json_string(selected_url.unwrap_or("")),
            json_string(message),
            ok
        );
        if let Err(err) = webview.evaluate_script(&script) {
            eprintln!("No se pudo actualizar la lista de marcadores: {err}");
        }
    }

    fn run(&mut self, shortcut: Shortcut) -> bool {
        match shortcut {
            Shortcut::NewTab => {
                self.open_tab();
                true
            }
            Shortcut::CloseTab => self.close_tab(),
            Shortcut::NextTab => {
                if self.tabs.len() > 1 {
                    let next = (self.active + 1) % self.tabs.len();
                    self.activate(next);
                }
                true
            }
            Shortcut::PreviousTab => {
                if self.tabs.len() > 1 {
                    let prev = (self.active + self.tabs.len() - 1) % self.tabs.len();
                    self.activate(prev);
                }
                true
            }
        }
    }

    /// Relee `blocklist.txt` solo si cambió desde la última carga.
    fn refresh_blocklist(&mut self) {
        let stamp = crate::blocker::stamp();
        if stamp != self.blocklist_stamp {
            self.blocker = Arc::new(Blocker::load());
            self.blocklist_stamp = stamp;
        }
    }

    /// Inserta una pestaña nueva justo después de la activa y la enfoca.
    fn open_tab(&mut self) {
        // Las pestañas nuevas usan la blocklist más reciente; las existentes
        // conservan la suya hasta que su WebView se recree.
        self.refresh_blocklist();

        let id = self.next_id;
        self.next_id += 1;

        let tab = Tab {
            id,
            url: START_URL.to_string(),
            title: String::new(),
            // Lazy loading: el WebView se crea al activar la pestaña.
            webview: None,
            last_used: Instant::now(),
        };

        let index = if self.tabs.is_empty() {
            0
        } else {
            (self.active + 1).min(self.tabs.len())
        };
        self.tabs.insert(index, tab);
        self.activate(index);
    }

    /// Cierra la pestaña activa. Devuelve `false` si era la última.
    fn close_tab(&mut self) -> bool {
        if self.tabs.is_empty() {
            return false;
        }

        // Al soltar el WebView se destruye su controlador WebView2.
        self.tabs.remove(self.active);

        if self.tabs.is_empty() {
            return false;
        }

        let next = self.active.min(self.tabs.len() - 1);
        self.activate(next);
        true
    }

    /// Deja visible y enfocada solo la pestaña indicada.
    fn activate(&mut self, index: usize) {
        let now = Instant::now();
        if self.active != index
            && let Some(previous) = self.tabs.get_mut(self.active)
        {
            previous.last_used = now;
        }
        self.active = index;
        if let Some(tab) = self.tabs.get_mut(index) {
            tab.last_used = now;
        }
        self.ensure_webview(index);

        let bounds = self.bounds();
        for (i, tab) in self.tabs.iter().enumerate() {
            if let Some(webview) = &tab.webview {
                if i == index {
                    let _ = webview.set_bounds(bounds);
                    let _ = webview.set_visible(true);
                    let _ = webview.focus();
                } else {
                    let _ = webview.set_visible(false);
                }
            }
        }

        self.update_title();
    }

    /// Destruye el WebView de las pestañas en segundo plano que superaron
    /// el tiempo de inactividad, conservando su URL y su título en memoria.
    /// Las pestañas que están reproduciendo audio se renuevan (snooze).
    pub fn hibernate_expired(&mut self) {
        let active = self.active;
        let now = Instant::now();
        let timeout = self.hibernation_timeout;

        for (index, tab) in self.tabs.iter_mut().enumerate() {
            if index == active || tab.webview.is_none() {
                continue;
            }
            if now.duration_since(tab.last_used) < timeout {
                continue;
            }

            if tab.webview.as_ref().is_some_and(webview_is_playing_audio) {
                // Renovar para que el próximo WaitUntil sea futuro y no girar
                // en vacío; se volverá a evaluar tras otro timeout.
                tab.last_used = now;
                continue;
            }

            if let Some(url) = tab.webview.as_ref().and_then(|webview| webview.url().ok())
                && !url.is_empty()
                && url != "about:blank"
            {
                tab.url = url;
            }
            // Al soltar el WebView se destruye su controlador WebView2.
            tab.webview = None;
        }
    }

    /// Próximo instante en que una pestaña en segundo plano debe hibernarse.
    pub fn next_hibernation(&self) -> Option<Instant> {
        self.tabs
            .iter()
            .enumerate()
            .filter(|(index, tab)| *index != self.active && tab.webview.is_some())
            .map(|(_, tab)| tab.last_used + self.hibernation_timeout)
            .min()
    }

    /// Crea el WebView de la pestaña si todavía no existe.
    fn ensure_webview(&mut self, index: usize) {
        if self.tabs[index].webview.is_some() {
            return;
        }

        let id = self.tabs[index].id;
        let url = self.tabs[index].url.clone();
        let bounds = self.bounds();

        match build_webview(
            &self.window,
            &mut self.context,
            Arc::clone(&self.blocker),
            &self.proxy,
            id,
            &url,
            bounds,
        ) {
            Ok(webview) => self.tabs[index].webview = Some(webview),
            Err(err) => eprintln!("No se pudo crear el WebView2: {err}"),
        }
    }

    fn bounds(&self) -> Rect {
        let size = self.window.inner_size();
        Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: PhysicalSize::new(size.width, size.height).into(),
        }
    }

    fn update_title(&self) {
        let total = self.tabs.len();
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let title = tab.title.trim();
        let title = if title.is_empty() {
            FALLBACK_TITLE
        } else {
            title
        };
        self.window
            .set_title(&format!("[{}/{}] {}", self.active + 1, total, title));
    }
}

/// Compara la URL del remitente IPC con la URL del documento principal.
/// Rechaza cadenas vacías y `about:blank`.
fn same_document(source: &str, current: &str) -> bool {
    let source = source.trim();
    let current = current.trim();
    if source.is_empty() || current.is_empty() {
        return false;
    }
    if source.eq_ignore_ascii_case("about:blank") || current.eq_ignore_ascii_case("about:blank") {
        return false;
    }
    source == current
}

/// `true` si el documento del WebView está reproduciendo audio.
/// Si la interfaz no está disponible o falla la consulta, devuelve `false`
/// (se mantiene el comportamiento de hibernación habitual).
fn webview_is_playing_audio(webview: &WebView) -> bool {
    let Ok(core8) = webview.webview().cast::<ICoreWebView2_8>() else {
        return false;
    };
    let mut playing = BOOL::default();
    unsafe { core8.IsDocumentPlayingAudio(&mut playing).is_ok() && playing.as_bool() }
}

fn config_path() -> PathBuf {
    let portable = crate::storage::exe_dir().join("config.txt");
    if portable.is_file() {
        return portable;
    }
    let fallback = crate::storage::data_dir().join("config.txt");
    if fallback.is_file() {
        fallback
    } else {
        portable
    }
}

fn load_hibernation_timeout() -> Duration {
    let contents = fs::read_to_string(config_path()).unwrap_or_default();
    parse_hibernation_timeout(&contents)
        .unwrap_or_else(|| Duration::from_secs(DEFAULT_HIBERNATION_SECS))
}

fn parse_hibernation_timeout(contents: &str) -> Option<Duration> {
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim().eq_ignore_ascii_case("hibernation_secs") {
            let secs = value.trim().parse::<u64>().ok()?;
            if secs == 0 || secs > MAX_HIBERNATION_SECS {
                return None;
            }
            return Some(Duration::from_secs(secs));
        }
    }
    None
}

fn build_webview(
    window: &Window,
    context: &mut WebContext,
    blocker: Arc<Blocker>,
    proxy: &EventLoopProxy<Event>,
    id: usize,
    url: &str,
    bounds: Rect,
) -> wry::Result<WebView> {
    let title_proxy = proxy.clone();
    let ipc_proxy = proxy.clone();

    // Sin `.with_url(...)`: primero se instala el bloqueador y recién después
    // se navega, para que la petición inicial también pase por el filtro.
    let webview = WebViewBuilder::new_with_web_context(context)
        .with_bounds(bounds)
        .with_visible(false)
        .with_background_color((255, 255, 255, 255))
        .with_default_context_menus(false)
        .with_browser_accelerator_keys(false)
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_initialization_script(SCRIPT)
        .with_ipc_handler(move |request: wry::http::Request<String>| {
            let source = request.uri().to_string();
            match parse_ipc_message(request.body()) {
                Some(IpcMessage::Bookmarks) => {
                    let _ = ipc_proxy.send_event(Event::Bookmarks { id, source });
                }
                Some(IpcMessage::Bookmark { url, title }) => {
                    let _ = ipc_proxy.send_event(Event::Bookmark {
                        id,
                        source,
                        url,
                        title,
                    });
                }
                Some(IpcMessage::BookmarkAction { url, action }) => {
                    let _ = ipc_proxy.send_event(Event::BookmarkAction {
                        id,
                        source,
                        url,
                        action,
                    });
                }
                Some(IpcMessage::Shortcut(shortcut)) => {
                    let _ = ipc_proxy.send_event(Event::Shortcut {
                        id,
                        source,
                        shortcut,
                    });
                }
                None => {}
            }
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(Event::Title { id, title });
        })
        .build_as_child(window)?;

    crate::blocker::attach(&webview, blocker)?;
    webview.load_url(url)?;
    Ok(webview)
}

const SCRIPT: &str = r##"
(function () {
  function matchShortcut(event) {
    const ctrl = event.ctrlKey || event.metaKey;
    const alt = event.altKey;
    const shift = event.shiftKey;
    const code = event.code;
    const key = event.key;

    if (ctrl && !alt && !shift && (code === "KeyL" || key === "l" || key === "L")) {
      return "url";
    }
    if (alt && !ctrl && (code === "ArrowLeft" || key === "ArrowLeft")) {
      return "back";
    }
    if (alt && !ctrl && (code === "ArrowRight" || key === "ArrowRight")) {
      return "forward";
    }
    if (ctrl && !alt && !shift && (code === "KeyR" || key === "r" || key === "R")) {
      return "reload";
    }
    if (ctrl && !alt && !shift && (code === "KeyD" || key === "d" || key === "D")) {
      return "bookmark";
    }
    if (ctrl && !alt && !shift && (code === "KeyT" || key === "t" || key === "T")) {
      return "new-tab";
    }
    if (ctrl && !alt && !shift && (code === "KeyW" || key === "w" || key === "W")) {
      return "close-tab";
    }
    if (ctrl && !alt && (code === "Tab" || key === "Tab")) {
      return shift ? "prev-tab" : "next-tab";
    }
    return null;
  }

  function sendNative(action) {
    try {
      if (window.ipc && typeof window.ipc.postMessage === "function") {
        window.ipc.postMessage(action);
        return true;
      }
    } catch (e) {}
    return false;
  }

  if (window.top !== window) {
    // En iframes, reenviar los atajos al frame principal.
    window.addEventListener("keydown", function (event) {
      const action = matchShortcut(event);
      if (!action) return;
      event.preventDefault();
      event.stopImmediatePropagation();
      try {
        window.top.postMessage({ __omowserShortcut: action }, "*");
      } catch (e) {}
    }, true);
    return;
  }

  if (window.__omowserOverlayInstalled) return;
  window.__omowserOverlayInstalled = true;

  const SEARCH_URL = "https://duckduckgo.com/?q=";

  // CSS vía constructable stylesheet para funcionar con CSP estricta
  // (`style-src` sin `unsafe-inline`); fallback a <style> si no existe.
  function installStyles(shadow, cssText) {
    try {
      if (typeof CSSStyleSheet === "function" && "adoptedStyleSheets" in shadow) {
        const sheet = new CSSStyleSheet();
        sheet.replaceSync(cssText);
        shadow.adoptedStyleSheets = [sheet];
        return;
      }
    } catch (e) {}
    const style = document.createElement("style");
    style.textContent = cssText;
    shadow.appendChild(style);
  }

  const OVERLAY_CSS = [
    ":host {",
    "  position:fixed;",
    "  top:12px;",
    "  left:50%;",
    "  transform:translateX(-50%);",
    "  width:min(680px, calc(100vw - 24px));",
    "  z-index:2147483647;",
    "  display:none;",
    "}",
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
    "input::placeholder { color:#9aa0a6; }",
    ".list {",
    "  margin-top:6px;",
    "  background:rgba(28,28,30,0.97);",
    "  border:1px solid rgba(255,255,255,0.22);",
    "  border-radius:10px;",
    "  box-shadow:0 8px 28px rgba(0,0,0,0.45);",
    "  overflow:hidden;",
    "  max-height:320px;",
    "  overflow-y:auto;",
    "  display:none;",
    "}",
    ".item {",
    "  padding:8px 12px;",
    "  cursor:pointer;",
    "  border-top:1px solid rgba(255,255,255,0.08);",
    "}",
    ".item:first-child { border-top:0; }",
    ".item.selected { background:rgba(138,180,248,0.22); }",
    ".item-title {",
    "  color:#f5f5f5;",
    "  font:14px/1.35 system-ui, -apple-system, 'Segoe UI', sans-serif;",
    "  white-space:nowrap;",
    "  overflow:hidden;",
    "  text-overflow:ellipsis;",
    "}",
    ".item-url {",
    "  color:#9aa0a6;",
    "  font:12px/1.35 system-ui, -apple-system, 'Segoe UI', sans-serif;",
    "  white-space:nowrap;",
    "  overflow:hidden;",
    "  text-overflow:ellipsis;",
    "}",
    ".empty {",
    "  padding:10px 12px;",
    "  color:#9aa0a6;",
    "  font:14px/1.35 system-ui, -apple-system, 'Segoe UI', sans-serif;",
    "}",
    ".menu {",
    "  position:absolute;",
    "  min-width:190px;",
    "  padding:4px 0;",
    "  background:rgba(28,28,30,0.98);",
    "  border:1px solid rgba(255,255,255,0.22);",
    "  border-radius:8px;",
    "  box-shadow:0 8px 24px rgba(0,0,0,0.5);",
    "  display:none;",
    "  z-index:1;",
    "}",
    ".menu-title {",
    "  padding:6px 12px;",
    "  color:#9aa0a6;",
    "  font:12px/1.35 system-ui, -apple-system, 'Segoe UI', sans-serif;",
    "  white-space:nowrap;",
    "}",
    ".menu-item {",
    "  padding:7px 12px;",
    "  cursor:pointer;",
    "  color:#f5f5f5;",
    "  font:13px/1.35 system-ui, -apple-system, 'Segoe UI', sans-serif;",
    "  white-space:nowrap;",
    "}",
    ".menu-item.selected { background:rgba(138,180,248,0.22); }",
    ".menu-item.danger { color:#ff8a80; }",
    "input[readonly] { color:#c7c7cc; }"
  ].join("\n");

  const TOAST_CSS = [
    ":host {",
    "  position:fixed;",
    "  left:50%;",
    "  bottom:26px;",
    "  transform:translateX(-50%);",
    "  z-index:2147483647;",
    "  display:none;",
    "  pointer-events:none;",
    "}",
    ".toast {",
    "  padding:7px 14px;",
    "  background:rgba(28,28,30,0.95);",
    "  border:1px solid rgba(255,255,255,0.22);",
    "  border-radius:8px;",
    "  box-shadow:0 6px 20px rgba(0,0,0,0.4);",
    "  color:#f5f5f5;",
    "  font:14px/1.35 system-ui, -apple-system, 'Segoe UI', sans-serif;",
    "  white-space:nowrap;",
    "  max-width:min(80vw, 520px);",
    "  overflow:hidden;",
    "  text-overflow:ellipsis;",
    "}"
  ].join("\n");

  let host = null;
  let input = null;
  let list = null;
  let menu = null;
  let open = false;
  let pendingShow = false;
  let bookmarks = [];
  let bookmarkListOpen = false;
  let awaitingBookmarks = false;
  let selectedBookmark = 0;
  let menuOpen = false;
  let menuMode = null;
  let menuIndex = 0;
  let bookmarkActionPending = false;

  const MENU_ACTIONS = "actions";
  const MENU_CONFIRM_DELETE = "confirm-delete";

  let toastHost = null;
  let toastBox = null;
  let toastTimer = null;

  function ensureToast() {
    if (toastHost && toastBox) return true;
    const root = document.documentElement || document.head || document.body;
    if (!root) return false;
    toastHost = document.createElement("div");
    toastHost.id = "__omowser_toast__";
    const shadow = toastHost.attachShadow({ mode: "closed" });
    installStyles(shadow, TOAST_CSS);
    toastBox = document.createElement("div");
    toastBox.className = "toast";
    shadow.appendChild(toastBox);
    root.appendChild(toastHost);
    return true;
  }

  window.__omowserToast = function (text) {
    try {
      if (!ensureToast()) return;
      toastBox.textContent = String(text == null ? "" : text);
      toastHost.style.display = "block";
      if (toastTimer) clearTimeout(toastTimer);
      toastTimer = setTimeout(function () {
        toastTimer = null;
        if (toastHost) toastHost.style.display = "none";
      }, 2000);
    } catch (e) {}
  };

  function ensureUi() {
    if (host) return true;

    const root = document.documentElement || document.head || document.body;
    if (!root) return false;

    host = document.createElement("div");
    host.id = "__omowser_url_overlay__";
    host.style.display = "none";
    root.appendChild(host);

    const shadow = host.attachShadow({ mode: "closed" });
    installStyles(shadow, OVERLAY_CSS);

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

    box.appendChild(icon);
    box.appendChild(input);
    shadow.appendChild(box);

    list = document.createElement("div");
    list.className = "list";
    shadow.appendChild(list);

    menu = document.createElement("div");
    menu.className = "menu";
    menu.style.display = "none";
    menu.addEventListener("mousedown", function (event) {
      // Evita que el clic saque el foco del input y rompa la navegación por teclado.
      event.preventDefault();
    });
    shadow.appendChild(menu);

    list.addEventListener("scroll", function () {
      if (menuOpen) closeBookmarkMenu();
    }, { passive: true });
    window.addEventListener("resize", function () {
      if (menuOpen) closeBookmarkMenu();
    });

    return true;
  }

  function pageUrl() {
    return location.protocol === "http:" || location.protocol === "https:"
      ? location.href
      : "";
  }

  function clearList() {
    closeBookmarkMenu();
    bookmarkActionPending = false;
    bookmarkListOpen = false;
    awaitingBookmarks = false;
    selectedBookmark = 0;
    if (list) {
      list.style.display = "none";
      list.textContent = "";
    }
    if (input) input.readOnly = false;
  }

  function closeBookmarkMenu() {
    menuOpen = false;
    menuMode = null;
    menuIndex = 0;
    if (menu) {
      menu.style.display = "none";
      menu.textContent = "";
    }
  }

  function currentBookmark() {
    return bookmarks[selectedBookmark] || null;
  }

  function menuEntries() {
    if (menuMode === MENU_CONFIRM_DELETE) {
      return [
        { label: "Cancelar", action: "cancel", danger: false },
        { label: "Eliminar", action: "delete", danger: true }
      ];
    }
    const bookmark = currentBookmark();
    const pinned = !!(bookmark && bookmark.pinned);
    return [
      { label: "Eliminar bookmark", action: "ask-delete", danger: true },
      {
        label: pinned ? "Desfijar bookmark" : "Fijar bookmark",
        action: pinned ? "unpin" : "pin",
        danger: false
      }
    ];
  }

  function updateMenuSelection() {
    if (!menu) return;
    const items = menu.querySelectorAll(".menu-item");
    items.forEach(function (item, index) {
      item.classList.toggle("selected", index === menuIndex);
    });
  }

  function positionBookmarkMenu() {
    if (!menu || !menuOpen || !host || !list) return;
    const rows = list.querySelectorAll(".item");
    const row = rows[selectedBookmark];
    if (!row) return;
    const hostRect = host.getBoundingClientRect();
    const rowRect = row.getBoundingClientRect();
    const menuRect = menu.getBoundingClientRect();
    let left = hostRect.width - menuRect.width;
    if (left < 0) left = 0;
    const gap = 4;
    let top = rowRect.bottom - hostRect.top + gap;
    if (rowRect.bottom + gap + menuRect.height > window.innerHeight) {
      top = rowRect.top - hostRect.top - menuRect.height - gap;
    }
    if (top < 0) top = 0;
    menu.style.left = left + "px";
    menu.style.top = top + "px";
  }

  function renderMenu() {
    if (!menu) return;
    menu.textContent = "";
    if (menuMode === MENU_CONFIRM_DELETE) {
      const heading = document.createElement("div");
      heading.className = "menu-title";
      heading.textContent = "¿Eliminar bookmark?";
      menu.appendChild(heading);
    }
    menuEntries().forEach(function (entry, index) {
      const item = document.createElement("div");
      item.className = "menu-item" + (entry.danger ? " danger" : "");
      item.classList.toggle("selected", index === menuIndex);
      item.textContent = entry.label;
      item.addEventListener("click", function (event) {
        event.preventDefault();
        event.stopPropagation();
        if (input && open) input.focus();
        if (menuOpen && !bookmarkActionPending) activateMenuItem(entry.action);
      });
      menu.appendChild(item);
    });
    menu.style.display = "block";
    positionBookmarkMenu();
  }

  function openBookmarkMenu() {
    if (!menu || !bookmarks.length || awaitingBookmarks || bookmarkActionPending) return;
    menuMode = MENU_ACTIONS;
    menuIndex = 0;
    menuOpen = true;
    renderMenu();
  }

  function sendBookmarkAction(message, errorText) {
    if (bookmarkActionPending) return;
    bookmarkActionPending = true;
    if (!sendNative(message)) {
      bookmarkActionPending = false;
      if (menuMode === MENU_CONFIRM_DELETE) {
        menuMode = MENU_ACTIONS;
        menuIndex = 0;
        renderMenu();
      }
      if (typeof window.__omowserToast === "function") {
        window.__omowserToast(errorText);
      }
    }
  }

  function activateMenuItem(action) {
    if (bookmarkActionPending) return;
    const bookmark = currentBookmark();
    if (action === "ask-delete") {
      if (!bookmark) return;
      menuMode = MENU_CONFIRM_DELETE;
      menuIndex = 0;
      renderMenu();
      return;
    }
    if (action === "cancel") {
      menuMode = MENU_ACTIONS;
      menuIndex = 0;
      renderMenu();
      return;
    }
    if (!bookmark || typeof bookmark.url !== "string" || !bookmark.url) return;
    if (action === "delete") {
      sendBookmarkAction(
        "bookmark-delete\n" + bookmark.url,
        "No se pudo eliminar el marcador"
      );
    } else if (action === "pin") {
      sendBookmarkAction(
        "bookmark-pin\n" + bookmark.url + "\n1",
        "No se pudo fijar el marcador"
      );
    } else if (action === "unpin") {
      sendBookmarkAction(
        "bookmark-pin\n" + bookmark.url + "\n0",
        "No se pudo desfijar el marcador"
      );
    }
  }

  function handleMenuKey(event) {
    if (!menuOpen || bookmarkActionPending) return;
    const entries = menuEntries();
    if (event.key === "ArrowDown") {
      if (entries.length > 0) {
        menuIndex = (menuIndex + 1) % entries.length;
        updateMenuSelection();
      }
    } else if (event.key === "ArrowUp") {
      if (entries.length > 0) {
        menuIndex = (menuIndex - 1 + entries.length) % entries.length;
        updateMenuSelection();
      }
    } else if (event.key === "Enter") {
      if (event.repeat) return;
      const entry = entries[menuIndex];
      if (entry) activateMenuItem(entry.action);
    } else if (event.key === "ArrowLeft" || event.key === "Escape") {
      if (menuMode === MENU_CONFIRM_DELETE) {
        menuMode = MENU_ACTIONS;
        menuIndex = 0;
        renderMenu();
      } else {
        closeBookmarkMenu();
      }
    }
  }

  function showListMessage(text) {
    if (!list) return;
    list.textContent = "";
    const message = document.createElement("div");
    message.className = "empty";
    message.textContent = text;
    list.appendChild(message);
    list.style.display = "block";
  }

  function updateSelection() {
    if (!list) return;
    const items = list.querySelectorAll(".item");
    items.forEach(function (item, index) {
      item.classList.toggle("selected", index === selectedBookmark);
      if (index === selectedBookmark && typeof item.scrollIntoView === "function") {
        item.scrollIntoView({ block: "nearest" });
      }
    });
  }

  function renderBookmarks() {
    if (!list) return;
    closeBookmarkMenu();
    list.textContent = "";
    if (bookmarks.length === 0) {
      showListMessage("No hay marcadores guardados");
      return;
    }
    if (selectedBookmark >= bookmarks.length) selectedBookmark = bookmarks.length - 1;
    if (selectedBookmark < 0) selectedBookmark = 0;

    bookmarks.forEach(function (bookmark, index) {
      const item = document.createElement("div");
      item.className = "item";

      const title = document.createElement("div");
      title.className = "item-title";
      title.textContent =
        (bookmark.pinned ? "\u2605 " : "") + (bookmark.title || bookmark.url);

      const url = document.createElement("div");
      url.className = "item-url";
      url.textContent = bookmark.url;

      item.appendChild(title);
      item.appendChild(url);
      item.addEventListener("click", function () {
        openBookmark(index);
      });
      list.appendChild(item);
    });

    list.style.display = "block";
    updateSelection();
  }

  function openBookmark(index) {
    const bookmark = bookmarks[index];
    if (!bookmark || typeof bookmark.url !== "string" || !bookmark.url) return;
    const url = bookmark.url;
    hide();
    window.location.href = url;
  }

  function requestBookmarks() {
    clearList();
    bookmarkListOpen = true;
    awaitingBookmarks = true;
    if (input) input.readOnly = true;
    showListMessage("Cargando marcadores...");
    sendNative("bookmarks");
  }

  function saveBookmark() {
    const url = location.href;
    if (!/^https?:\/\//i.test(url)) return;
    const title = (document.title || "").replace(/\s+/g, " ").trim();
    sendNative("bookmark\n" + url + "\n" + title);
  }

  function parseBookmarkItems(items) {
    const parsed = [];
    if (Array.isArray(items)) {
      items.forEach(function (item) {
        if (item && typeof item.url === "string" && item.url) {
          parsed.push({
            url: item.url,
            title: typeof item.title === "string" && item.title ? item.title : item.url,
            pinned: item.pinned === true
          });
        }
      });
    }
    return parsed;
  }

  window.__omowserBookmarks = function (items) {
    bookmarks = parseBookmarkItems(items);
    awaitingBookmarks = false;
    if (open && bookmarkListOpen) {
      selectedBookmark = 0;
      renderBookmarks();
    }
  };

  window.__omowserBookmarkResult = function (items, selectedUrl, message, ok) {
    bookmarks = parseBookmarkItems(items);
    awaitingBookmarks = false;
    bookmarkActionPending = false;
    if (ok) {
      selectedBookmark = 0;
      if (typeof selectedUrl === "string" && selectedUrl) {
        const index = bookmarks.findIndex(function (bookmark) {
          return bookmark.url === selectedUrl;
        });
        if (index >= 0) selectedBookmark = index;
      }
    } else if (selectedBookmark >= bookmarks.length) {
      selectedBookmark = Math.max(0, bookmarks.length - 1);
    }
    closeBookmarkMenu();
    if (open && bookmarkListOpen) {
      renderBookmarks();
      if (input) input.focus();
    }
    if (typeof message === "string" && message &&
        typeof window.__omowserToast === "function") {
      window.__omowserToast(message);
    }
  };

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
    clearList();
    host.style.display = "block";
    input.value = pageUrl();
    input.focus();
    input.select();
  }

  function hide() {
    if (!open) return;
    open = false;
    pendingShow = false;
    clearList();
    host.style.display = "none";
    input.value = "";
    input.blur();
  }

  // localhost, 127.x.x.x, 0.0.0.0 y [::1] se abren por http.
  const LOCAL_HOST =
    /^(?:localhost|127(?:\.\d{1,3}){3}|0\.0\.0\.0|\[::1\])(?::\d+)?(?:[/?#]|$)/i;

  // Devuelve la URL a navegar, o null si hay que buscar en DuckDuckGo.
  function toUrl(value) {
    if (/^https?:\/\//i.test(value)) {
      return value;
    }
    if (LOCAL_HOST.test(value)) {
      return "http://" + value;
    }
    // Sin espacios y con un punto: se asume dominio.
    if (!/\s/.test(value) && value.includes(".")) {
      return "https://" + value;
    }
    return null;
  }

  function go(raw) {
    const value = raw.trim();
    if (!value) {
      hide();
      return;
    }
    if (value.toLowerCase() === ":b") {
      requestBookmarks();
      return;
    }

    const target = toUrl(value) || SEARCH_URL + encodeURIComponent(value);

    hide();
    window.location.href = target;
  }

  function runShortcut(action) {
    if (action === "url") {
      if (open) {
        if (bookmarkListOpen) {
          clearList();
          input.value = pageUrl();
        }
        input.readOnly = false;
        input.focus();
        input.select();
      } else {
        show();
      }
      return;
    }

    if (action === "bookmark") {
      saveBookmark();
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
      return;
    }

    if (action === "new-tab" || action === "close-tab" ||
        action === "next-tab" || action === "prev-tab") {
      hide();
      sendNative(action);
    }
  }

  function isOverlayEvent(event) {
    return open && host !== null && event.composedPath().indexOf(host) !== -1;
  }

  // El teclado del overlay se atiende y se corta acá, en fase de captura y
  // antes que cualquier handler de la página: desde fuera del shadow root el
  // evento se ve con target = host (un div), y sitios como DuckDuckGo enfocan
  // su propio buscador al detectar teclas "fuera" de un input.
  window.addEventListener("keydown", function (event) {
    const action = matchShortcut(event);
    if (action) {
      event.preventDefault();
      event.stopImmediatePropagation();
      runShortcut(action);
      return;
    }

    if (isOverlayEvent(event)) {
      event.stopImmediatePropagation();

      if (bookmarkListOpen) {
        event.preventDefault();
        if (menuOpen) {
          handleMenuKey(event);
          return;
        }
        if (event.key === "ArrowDown") {
          if (bookmarks.length > 0) {
            selectedBookmark = (selectedBookmark + 1) % bookmarks.length;
            updateSelection();
          }
        } else if (event.key === "ArrowUp") {
          if (bookmarks.length > 0) {
            selectedBookmark = (selectedBookmark - 1 + bookmarks.length) % bookmarks.length;
            updateSelection();
          }
        } else if (event.key === "ArrowRight") {
          if (!event.repeat) openBookmarkMenu();
        } else if (event.key === "Enter") {
          if (!bookmarkActionPending && !awaitingBookmarks && bookmarks.length > 0) {
            openBookmark(selectedBookmark);
          }
        } else if (event.key === "Escape") {
          hide();
        }
        return;
      }

      if (event.key === "Escape") {
        event.preventDefault();
        hide();
      } else if (event.key === "Enter") {
        event.preventDefault();
        go(input.value);
      }
      return;
    }

    if (event.key === "Escape" && open) {
      event.preventDefault();
      event.stopImmediatePropagation();
      hide();
    }
  }, true);

  ["keypress", "keyup"].forEach(function (type) {
    window.addEventListener(type, function (event) {
      if (isOverlayEvent(event)) event.stopImmediatePropagation();
    }, true);
  });

  // Si la página se queda con el foco mientras el overlay está abierto,
  // devolverlo al campo de URL.
  document.addEventListener("focusin", function (event) {
    if (!open || host === null) return;
    if (event.composedPath().indexOf(host) !== -1) return;
    input.focus();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_document_acepta_url_igual() {
        assert!(same_document(
            "https://example.com/a?b=1",
            "https://example.com/a?b=1"
        ));
    }

    #[test]
    fn same_document_rechaza_url_de_iframe() {
        assert!(!same_document(
            "https://ads.example/iframe",
            "https://example.com/"
        ));
    }

    #[test]
    fn same_document_rechaza_url_distinta() {
        assert!(!same_document(
            "https://example.com/otra",
            "https://example.com/"
        ));
        assert!(!same_document("", "https://example.com/"));
        assert!(!same_document("https://example.com/", ""));
    }

    #[test]
    fn same_document_rechaza_about_blank() {
        assert!(!same_document("about:blank", "about:blank"));
        assert!(!same_document("about:blank", "https://example.com/"));
        assert!(!same_document("https://example.com/", "about:blank"));
    }

    #[test]
    fn parsea_acciones_de_marcador() {
        assert_eq!(
            parse_ipc_message("bookmark-delete\nhttps://a.test/x"),
            Some(IpcMessage::BookmarkAction {
                url: "https://a.test/x".to_string(),
                action: BookmarkAction::Delete,
            })
        );
        assert_eq!(
            parse_ipc_message("bookmark-pin\nhttps://a.test\n1"),
            Some(IpcMessage::BookmarkAction {
                url: "https://a.test".to_string(),
                action: BookmarkAction::SetPinned(true),
            })
        );
        assert_eq!(
            parse_ipc_message("bookmark-pin\nhttps://a.test\n0"),
            Some(IpcMessage::BookmarkAction {
                url: "https://a.test".to_string(),
                action: BookmarkAction::SetPinned(false),
            })
        );
        for invalid in [
            "bookmark-delete\n",
            "bookmark-delete\nhttps://a.test\nextra",
            "bookmark-pin\n",
            "bookmark-pin\nhttps://a.test",
            "bookmark-pin\nhttps://a.test\n",
            "bookmark-pin\nhttps://a.test\n2",
            "bookmark-pin\n\n1",
        ] {
            assert_eq!(parse_ipc_message(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn parsea_timeout_de_hibernacion() {
        assert_eq!(
            parse_hibernation_timeout("hibernation_secs=42\n"),
            Some(Duration::from_secs(42))
        );
        assert_eq!(
            parse_hibernation_timeout("# config\n  HIBERNATION_SECS = 10 \n"),
            Some(Duration::from_secs(10))
        );
        assert_eq!(parse_hibernation_timeout("hibernation_secs=0\n"), None);
        assert_eq!(parse_hibernation_timeout("hibernation_secs=abc\n"), None);
        assert_eq!(parse_hibernation_timeout("otra=1\n"), None);
        assert_eq!(parse_hibernation_timeout(""), None);
    }
}
