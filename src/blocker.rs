use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    time::SystemTime,
};

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
    ICoreWebView2_22,
};
use webview2_com::{WebResourceRequestedEventHandler, take_pwstr};
use windows::core::{HSTRING, Interface, PWSTR};
use wry::{WebView, WebViewExtWindows};

use crate::storage;

/// Lista de dominios bloqueados leída de `blocklist.txt`.
#[derive(Debug, Default)]
pub struct Blocker {
    domains: HashSet<String>,
}

/// Archivo de blocklist activo: en modo instalado solo en la carpeta de datos;
/// en modo portable, primero junto al ejecutable y luego en la carpeta de datos.
pub fn resolved_file() -> Option<PathBuf> {
    let exe = storage::exe_dir();
    let data = storage::data_dir();
    let installed = storage::is_installed();
    if installed {
        return storage::resolve_blocklist_file(
            &exe,
            &data,
            true,
            false,
            data.join("blocklist.txt").is_file(),
        );
    }
    let portable = exe.join("blocklist.txt");
    let fallback = data.join("blocklist.txt");
    storage::resolve_blocklist_file(&exe, &data, false, portable.is_file(), fallback.is_file())
}

/// Marca (ruta + mtime) del archivo de blocklist actual para detectar cambios.
pub fn stamp() -> Option<(PathBuf, SystemTime)> {
    let path = resolved_file()?;
    let modified = fs::metadata(&path).ok()?.modified().ok()?;
    Some((path, modified))
}

impl Blocker {
    /// Lee `blocklist.txt` resolviendo primero la carpeta del ejecutable y
    /// luego el directorio de datos. Si no existe o está vacío, queda vacío.
    pub fn load() -> Self {
        let Some(path) = resolved_file() else {
            return Self::default();
        };
        Self::from_file(&path)
    }

    pub fn from_file(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(contents) => Self::from_rules(&contents),
            Err(_) => Self::default(),
        }
    }

    pub fn from_rules(contents: &str) -> Self {
        let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
        let mut domains = HashSet::new();
        for line in contents.lines() {
            if let Some(rule) = normalize_rule(line) {
                domains.insert(rule);
            }
        }
        Self { domains }
    }

    pub fn is_empty(&self) -> bool {
        self.domains.is_empty()
    }

    /// `true` si la URL pertenece a un dominio bloqueado o a un subdominio suyo.
    pub fn is_blocked(&self, url: &str) -> bool {
        if self.domains.is_empty() {
            return false;
        }
        match host_from_url(url) {
            Some(host) => {
                let host = host.to_ascii_lowercase();
                self.is_normalized_host_blocked(&host)
            }
            None => false,
        }
    }

    /// `host` ya viene en minúsculas y sin punto final.
    fn is_normalized_host_blocked(&self, host: &str) -> bool {
        if host.is_empty() {
            return false;
        }
        if self.domains.contains(host) {
            return true;
        }
        for (index, byte) in host.bytes().enumerate() {
            if byte == b'.' && self.domains.contains(&host[index + 1..]) {
                return true;
            }
        }
        false
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.domains.len()
    }
}

/// Normaliza una línea de `blocklist.txt` a un dominio en minúsculas.
fn normalize_rule(line: &str) -> Option<String> {
    let line = line.split('#').next()?.trim();
    if line.is_empty() {
        return None;
    }

    let lower = line.to_ascii_lowercase();
    let mut rule = lower.as_str();

    if let Some(rest) = rule
        .strip_prefix("http://")
        .or_else(|| rule.strip_prefix("https://"))
    {
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        rule = &rest[..end];
    }

    rule = rule.strip_prefix("||").unwrap_or(rule);
    rule = rule.strip_prefix("*.").unwrap_or(rule);
    rule = rule.strip_prefix('.').unwrap_or(rule);
    rule = rule
        .trim_end_matches('^')
        .trim_end_matches('/')
        .trim_end_matches('.');

    if rule.is_empty() || rule.chars().any(char::is_whitespace) {
        return None;
    }
    Some(rule.to_string())
}

/// Extrae el host (sin esquema, usuario, puerto, ruta ni punto final)
/// de una URL. No modifica mayúsculas: el llamador lo pasa a minúsculas una vez.
fn host_from_url(url: &str) -> Option<&str> {
    let scheme_end = url.find("://")?;
    let rest = &url[scheme_end + 3..];
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let mut authority = &rest[..authority_end];

    if let Some(at) = authority.rfind('@') {
        authority = &authority[at + 1..];
    }
    if authority.is_empty() {
        return None;
    }

    let host = if let Some(after_bracket) = authority.strip_prefix('[') {
        let close = after_bracket.find(']')?;
        &after_bracket[..close]
    } else {
        match authority.rfind(':') {
            Some(port) => &authority[..port],
            None => authority,
        }
    };

    let host = host.trim_end_matches('.');
    if host.is_empty() {
        return None;
    }
    Some(host)
}

/// Instala la intercepción de peticiones en un WebView2.
/// Debe llamarse antes de navegar por primera vez a la URL inicial.
pub fn attach(webview: &WebView, blocker: Arc<Blocker>) -> wry::Result<()> {
    if blocker.is_empty() {
        return Ok(());
    }

    let core = webview.webview();
    let env = webview.environment();

    unsafe {
        let filter = HSTRING::from("*");
        match core.cast::<ICoreWebView2_22>() {
            Ok(core22) => {
                core22
                    .AddWebResourceRequestedFilterWithRequestSourceKinds(
                        &filter,
                        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
                        COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
                    )
                    .map_err(to_wry_error)?;
            }
            Err(_) => {
                core.AddWebResourceRequestedFilter(&filter, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)
                    .map_err(to_wry_error)?;
            }
        }

        let mut token = 0i64;
        core.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let request = args.Request()?;
                let mut raw_uri = PWSTR::null();
                request.Uri(&mut raw_uri)?;
                let uri = take_pwstr(raw_uri);

                if blocker.is_blocked(&uri) {
                    let response = env.CreateWebResourceResponse(
                        None::<&windows::Win32::System::Com::IStream>,
                        403,
                        &HSTRING::from("Forbidden"),
                        &HSTRING::from("Content-Type: text/plain"),
                    )?;
                    args.SetResponse(&response)?;
                }
                Ok(())
            })),
            &mut token,
        )
        .map_err(to_wry_error)?;
    }

    Ok(())
}

fn to_wry_error(err: windows::core::Error) -> wry::Error {
    wry::Error::WebView2Error(webview2_com::Error::WindowsError(err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloquea_dominio_y_subdominios() {
        let blocker = Blocker::from_rules("# ads\nads.example.com\ndoubleclick.net\n");
        assert_eq!(blocker.len(), 2);
        assert!(blocker.is_blocked("https://ads.example.com/a.js"));
        assert!(blocker.is_blocked("http://doubleclick.net/"));
        assert!(blocker.is_blocked("https://sub.doubleclick.net/x?y=1"));
        assert!(blocker.is_blocked("https://ADS.EXAMPLE.COM:443/x"));
        assert!(blocker.is_blocked("https://ads.example.com./x"));
        assert!(!blocker.is_blocked("https://example.com./x"));
        assert!(!blocker.is_blocked("https://notdoubleclick.net/"));
        assert!(!blocker.is_blocked("https://example.com/"));
        assert!(!blocker.is_blocked("https://example.com/ads.example.com"));
        assert!(!blocker.is_blocked("about:blank"));
    }

    #[test]
    fn normaliza_reglas_y_hosts() {
        let blocker = Blocker::from_rules(
            "\u{feff}  *.Tracker.example  \n.example.org\nhttp://foo.test/path\n||bar.test^\n\n# comentario\n",
        );
        assert_eq!(blocker.len(), 4);
        assert!(blocker.is_blocked("https://cdn.tracker.example/x"));
        assert!(blocker.is_blocked("https://a.example.org/x"));
        assert!(blocker.is_blocked("http://foo.test/"));
        assert!(blocker.is_blocked("https://bar.test/x"));
        assert!(!blocker.is_blocked("https://tracker.example.evil.com/"));
    }

    #[test]
    fn lista_vacia_no_bloquea() {
        let blocker = Blocker::from_rules("");
        assert!(blocker.is_empty());
        assert!(!blocker.is_blocked("https://example.com/"));
    }
}
