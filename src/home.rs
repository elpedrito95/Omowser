use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::storage;

const HOME_TEMPLATE: &str = include_str!("../assets/home.html");

/// Plantilla embebida de la página de inicio local.
pub fn html() -> &'static str {
    HOME_TEMPLATE
}

/// Ruta de `home.html`: en modo instalado siempre en `%LOCALAPPDATA%\Omowser`;
/// en modo portable, primero junto al ejecutable y si no en la carpeta de
/// datos. Si falta el archivo, se escribe la plantilla embebida.
pub fn resolved_path() -> PathBuf {
    let exe = storage::exe_dir();
    let installed = storage::is_installed();
    let data = storage::data_dir();

    if installed {
        // Modo instalado: no se consulta la carpeta del ejecutable.
        let target = storage::resolve_home_file(&exe, &data, true, false, false);
        ensure_home_file(&target);
        return target;
    }

    let portable_exists = exe.join("home.html").is_file();
    let target = storage::resolve_home_file(
        &exe,
        &data,
        false,
        portable_exists,
        data.join("home.html").is_file(),
    );
    if !portable_exists {
        ensure_home_file(&target);
    }
    target
}

/// Crea la carpeta y escribe la plantilla embebida si `home.html` falta.
fn ensure_home_file(target: &Path) {
    if target.is_file() {
        return;
    }
    if let Some(parent) = target.parent()
        && !parent.as_os_str().is_empty()
        && let Err(err) = fs::create_dir_all(parent)
    {
        eprintln!("No se pudo crear la carpeta de la página de inicio: {err}");
    }
    if let Err(err) = fs::write(target, html()) {
        eprintln!("No se pudo escribir la página de inicio: {err}");
    }
}

#[cfg(test)]
fn resolve_in(exe_dir: &Path, data_dir: &Path) -> PathBuf {
    let portable_exists = exe_dir.join("home.html").is_file();
    let target = storage::resolve_home_file(
        exe_dir,
        data_dir,
        false,
        portable_exists,
        data_dir.join("home.html").is_file(),
    );
    if !portable_exists {
        ensure_home_file(&target);
    }
    target
}

/// URL `file:///...` de `home.html` con separadores `/` y percent-encoding
/// de todo byte fuera de `A-Za-z0-9-._~/:`.
pub fn url() -> String {
    file_url(&resolved_path())
}

fn file_url(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    let encoded = percent_encode(&raw);
    if raw.starts_with("//") {
        format!("file:{encoded}")
    } else if raw.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let allowed =
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/' | b':');
        if allowed {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn percent_decode(value: &str) -> Vec<u8> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
        {
            out.push((high << 4) | low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    out
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Normaliza una URL `file:` para compararla: esquema y letra de unidad en
/// minúsculas y percent-encoding decodificado. Devuelve `None` si no es `file:`.
pub(crate) fn normalize_file_url(url: &str) -> Option<String> {
    let url = url.trim();
    if url.len() < 5 || !url[..5].eq_ignore_ascii_case("file:") {
        return None;
    }
    let decoded = percent_decode(&url[5..]);
    let text = String::from_utf8_lossy(&decoded).replace('\\', "/");
    if text.is_empty() {
        return None;
    }
    let leading = text.bytes().take_while(|byte| *byte == b'/').count();
    if leading > 0 {
        let rest = &text[leading..];
        let mut chars = rest.chars();
        if let (Some(drive), Some(':')) = (chars.next(), chars.next())
            && drive.is_ascii_alphabetic()
        {
            let mut out = String::with_capacity(text.len());
            out.push_str(&text[..leading]);
            out.push(drive.to_ascii_lowercase());
            out.push(':');
            out.push_str(&rest[2..]);
            return Some(format!("file:{out}"));
        }
    }
    Some(format!("file:{text}"))
}

/// `true` si `candidate` es la URL del `home.html` resuelto actualmente.
pub fn is_home_url(candidate: &str) -> bool {
    is_home_url_for(candidate, &url())
}

fn is_home_url_for(candidate: &str, home_url: &str) -> bool {
    match (normalize_file_url(candidate), normalize_file_url(home_url)) {
        (Some(candidate), Some(home)) => candidate == home,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "omowser-home-{name}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn resuelve_portable_datos_y_crea_por_defecto() {
        let base = temp_dir("resolve");
        let exe = base.join("exe");
        let data = base.join("data");
        fs::create_dir_all(&exe).unwrap();
        fs::create_dir_all(&data).unwrap();

        // Sin archivos: escribe la plantilla en la carpeta de datos.
        let created = resolve_in(&exe, &data);
        assert_eq!(created, data.join("home.html"));
        assert_eq!(fs::read_to_string(&created).unwrap(), html());
        assert!(!exe.join("home.html").exists());

        // Si existe en datos, se usa esa.
        fs::write(&created, "<!doctype html><title>Datos</title>").unwrap();
        assert_eq!(resolve_in(&exe, &data), created);
        assert_eq!(
            fs::read_to_string(resolve_in(&exe, &data)).unwrap(),
            "<!doctype html><title>Datos</title>"
        );

        // Si existe junto al ejecutable, gana el modo portable.
        let portable = exe.join("home.html");
        fs::write(&portable, "<!doctype html><title>Portable</title>").unwrap();
        assert_eq!(resolve_in(&exe, &data), portable);
        assert_eq!(
            fs::read_to_string(resolve_in(&exe, &data)).unwrap(),
            "<!doctype html><title>Portable</title>"
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn construye_file_url_con_encoding() {
        assert_eq!(
            file_url(Path::new(
                r"C:\Users\Pedro\Proyectos Activos\Omowser\home.html"
            )),
            "file:///C:/Users/Pedro/Proyectos%20Activos/Omowser/home.html"
        );
        assert_eq!(
            file_url(Path::new(r"C:\Users\José\a#b?c%d.html")),
            "file:///C:/Users/Jos%C3%A9/a%23b%3Fc%25d.html"
        );
        assert_eq!(
            file_url(Path::new(r"\\server\share\home.html")),
            "file://server/share/home.html"
        );
    }

    #[test]
    fn html_tiene_formulario_y_hooks_del_selector() {
        let page = html();
        assert!(page.starts_with("<!doctype html>"));
        assert!(page.contains("lang=\"es\""));
        assert!(page.contains("<title>Nueva pestaña</title>"));
        assert!(page.contains("Content-Security-Policy"));
        assert!(page.contains("default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; form-action https:"));
        assert!(page.contains("action=\"https://lite.duckduckgo.com/lite/\""));
        assert!(page.contains("name=\"q\""));
        assert!(page.contains("id=\"engine\""));
        assert!(page.contains("autofocus"));
        assert!(page.contains("__omowserHomeSearchConfig"));
        assert!(page.contains("__omowserHomeSearchResult"));
        assert!(page.contains("\"search-config\""));
        assert!(page.contains("\"search-engine\\n\""));
    }

    #[test]
    fn identifica_url_de_inicio_con_variantes() {
        let home = "file:///C:/Users/Jos%C3%A9/Proyectos%20Activos/home.html";
        assert!(is_home_url_for(
            "file:///C:/Users/Jos%C3%A9/Proyectos%20Activos/home.html",
            home
        ));
        assert!(is_home_url_for(
            "FILE:///c:/Users/José/Proyectos Activos/home.html",
            home
        ));
        assert!(!is_home_url_for(
            "file:///C:/Users/Jos%C3%A9/Proyectos%20Activos/other.html",
            home
        ));
        assert!(!is_home_url_for("https://example.com/", home));
        assert!(!is_home_url_for("about:blank", home));
        assert!(!is_home_url_for("", home));
    }

    #[test]
    fn normaliza_file_urls_equivalentes() {
        assert_eq!(
            normalize_file_url("FILE:///C:/Users/Jos%C3%A9/home.html"),
            normalize_file_url("file:///c:/Users/José/home.html")
        );
        assert_eq!(normalize_file_url("https://example.com/"), None);
    }
}
