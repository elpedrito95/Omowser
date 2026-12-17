use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// Marcador individual persistido como `URL | Título`.
#[derive(Clone)]
struct Bookmark {
    url: String,
    title: String,
}

/// Resultado de intentar guardar un marcador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkOutcome {
    Added,
    Updated,
    Unchanged,
    Rejected,
}

/// Persistencia local de marcadores en `bookmarks.txt` dentro de `data_dir()`.
pub struct Storage {
    path: PathBuf,
    bookmarks: Vec<Bookmark>,
}

/// Carpeta del ejecutable actual.
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Carpeta de datos de la app: junto al ejecutable si se puede escribir;
/// si no (p. ej. Program Files), `%LOCALAPPDATA%\Omowser`.
pub fn data_dir() -> PathBuf {
    let dir = exe_dir();
    if is_dir_writable(&dir) {
        return dir;
    }
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let fallback = base.join("Omowser");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

/// Carpeta del perfil de WebView2. Respeta un perfil portable ya existente
/// junto al ejecutable (incluido el nombre legado `omowser.exe.WebView2`).
pub fn profile_dir() -> PathBuf {
    let exe = exe_dir();
    let exe_name = std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "omowser.exe".to_string());

    let legacy = exe.join(format!("{exe_name}.WebView2"));
    if legacy.is_dir() {
        return legacy;
    }
    let portable = exe.join("WebView2");
    if portable.is_dir() {
        return portable;
    }
    if is_dir_writable(&exe) {
        portable
    } else {
        data_dir().join("WebView2")
    }
}

fn is_dir_writable(dir: &Path) -> bool {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let probe = dir.join(format!(
        ".omowser-write-test-{}-{stamp}",
        std::process::id()
    ));
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
    {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

impl Storage {
    /// Carga los marcadores desde `data_dir()/bookmarks.txt`.
    pub fn load() -> Self {
        Self::from_file(data_dir().join("bookmarks.txt"))
    }

    fn from_file(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let tmp = sidecar(&path, "tmp");
        let bak = sidecar(&path, "bak");
        let _ = fs::remove_file(&tmp);

        if path.exists() {
            // El principal es válido; cualquier backup viejo es obsoleto.
            let _ = fs::remove_file(&bak);
        } else if bak.is_file() {
            // Recuperación: quedó un backup de una escritura interrumpida.
            if fs::rename(&bak, &path).is_err() {
                let bookmarks = fs::read_to_string(&bak)
                    .map(|contents| parse_bookmarks(&contents))
                    .unwrap_or_default();
                return Self { path, bookmarks };
            }
        }

        let bookmarks = fs::read_to_string(&path)
            .map(|contents| parse_bookmarks(&contents))
            .unwrap_or_default();
        Self { path, bookmarks }
    }

    /// Agrega un marcador o actualiza el título si la URL ya estaba guardada.
    pub fn add_bookmark(&mut self, url: &str, title: &str) -> io::Result<BookmarkOutcome> {
        let Some(url) = normalize_url(url) else {
            return Ok(BookmarkOutcome::Rejected);
        };
        let title = normalize_title(title, &url);
        let key = canonical_url(&url);

        let existing = self
            .bookmarks
            .iter()
            .position(|bookmark| canonical_url(&bookmark.url) == key);

        match existing {
            Some(index) => {
                if self.bookmarks[index].title == title {
                    return Ok(BookmarkOutcome::Unchanged);
                }
                let previous = std::mem::replace(&mut self.bookmarks[index].title, title);
                if let Err(err) = self.persist() {
                    self.bookmarks[index].title = previous;
                    return Err(err);
                }
                Ok(BookmarkOutcome::Updated)
            }
            None => {
                self.bookmarks.push(Bookmark { url, title });
                if let Err(err) = self.persist() {
                    self.bookmarks.pop();
                    return Err(err);
                }
                Ok(BookmarkOutcome::Added)
            }
        }
    }

    fn persist(&self) -> io::Result<()> {
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        write_atomic(&self.path, serialize_bookmarks(&self.bookmarks).as_bytes())
    }

    /// Serializa los marcadores como arreglo JSON para pasarlos al overlay.
    pub fn to_json(&self) -> String {
        let mut out = String::from("[");
        for (index, bookmark) in self.bookmarks.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str("{\"url\":\"");
            push_json_string(&mut out, &bookmark.url);
            out.push_str("\",\"title\":\"");
            push_json_string(&mut out, &bookmark.title);
            out.push_str("\"}");
        }
        out.push(']');
        out
    }
}

fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_os_string();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

/// Escritura recuperable: tmp + `sync_all`, backup del principal y rename final.
fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = sidecar(path, "tmp");
    let bak = sidecar(path, "bak");

    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }

    let had_main = path.exists();
    if had_main {
        let _ = fs::remove_file(&bak);
        if let Err(err) = fs::rename(path, &bak) {
            let _ = fs::remove_file(&tmp);
            return Err(err);
        }
    }

    if let Err(err) = fs::rename(&tmp, path) {
        if had_main {
            let _ = fs::rename(&bak, path);
        }
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }

    if had_main {
        let _ = fs::remove_file(&bak);
    }
    Ok(())
}

fn parse_bookmarks(contents: &str) -> Vec<Bookmark> {
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let mut bookmarks: Vec<Bookmark> = Vec::new();

    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let (url, title) = match line.split_once('|') {
            Some((url, title)) => (url.trim(), title.trim()),
            None => (line, ""),
        };
        let Some(url) = normalize_url(url) else {
            continue;
        };
        let title = normalize_title(title, &url);
        let key = canonical_url(&url);

        match bookmarks
            .iter_mut()
            .find(|bookmark| canonical_url(&bookmark.url) == key)
        {
            Some(existing) => existing.title = title,
            None => bookmarks.push(Bookmark { url, title }),
        }
    }

    bookmarks
}

fn serialize_bookmarks(bookmarks: &[Bookmark]) -> String {
    let mut out = String::new();
    for bookmark in bookmarks {
        out.push_str(&bookmark.url);
        out.push_str(" | ");
        out.push_str(&bookmark.title);
        out.push('\n');
    }
    out
}

/// Acepta solo URLs web de una sola línea con host no vacío.
fn normalize_url(raw: &str) -> Option<String> {
    let url = raw.trim();
    if url.is_empty()
        || url
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '|')
    {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host_port = match authority.rfind('@') {
        Some(at) => &authority[at + 1..],
        None => authority,
    };
    if host_port.is_empty() {
        return None;
    }

    let host = if let Some(after_bracket) = host_port.strip_prefix('[') {
        let close = after_bracket.find(']')?;
        &after_bracket[..close]
    } else {
        match host_port.rfind(':') {
            Some(port) => &host_port[..port],
            None => host_port,
        }
    };
    if host.trim_end_matches('.').is_empty() {
        return None;
    }
    Some(url.to_string())
}

/// Clave de deduplicación: esquema y autoridad en minúsculas,
/// ruta/query/fragment intactos.
fn canonical_url(url: &str) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_ascii_lowercase();
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let mut out = String::with_capacity(url.len());
    out.push_str(&scheme.to_ascii_lowercase());
    out.push_str("://");
    out.push_str(&rest[..authority_end].to_ascii_lowercase());
    out.push_str(&rest[authority_end..]);
    out
}

/// Colapsa espacios y saltos de línea; si el título queda vacío usa la URL.
fn normalize_title(raw: &str, url: &str) -> String {
    let title: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        url.to_string()
    } else {
        title
    }
}

fn push_json_string(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            ch if (ch as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_path(name: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "omowser-storage-{name}-{}-{stamp}.txt",
            std::process::id()
        ))
    }

    #[test]
    fn carga_formato_y_omite_lineas_invalidas() {
        let bookmarks = parse_bookmarks(
            "\u{feff}https://a.test | Titulo A\r\n\
             \r\n\
             # comentario\n\
             https://b.test/x|B | con pipe\n\
             about:blank | No\n\
             https://a.test | Nuevo A\n\
             sin-separador\n",
        );
        assert_eq!(bookmarks.len(), 2);
        assert_eq!(bookmarks[0].url, "https://a.test");
        assert_eq!(bookmarks[0].title, "Nuevo A");
        assert_eq!(bookmarks[1].url, "https://b.test/x");
        assert_eq!(bookmarks[1].title, "B | con pipe");
    }

    #[test]
    fn guarda_y_recarga_url_pipe_titulo() {
        let path = temp_path("roundtrip");
        let _ = fs::remove_file(&path);

        let mut storage = Storage::from_file(&path);
        assert_eq!(
            storage
                .add_bookmark("https://example.com/a?b=1", "Ejemplo  con\nsalto")
                .unwrap(),
            BookmarkOutcome::Added
        );

        let saved = fs::read_to_string(&path).unwrap();
        assert_eq!(saved, "https://example.com/a?b=1 | Ejemplo con salto\n");
        assert!(!sidecar(&path, "tmp").exists());
        assert!(!sidecar(&path, "bak").exists());

        let mut reloaded = Storage::from_file(&path);
        assert_eq!(reloaded.to_json(), storage.to_json());
        assert_eq!(
            reloaded.to_json(),
            "[{\"url\":\"https://example.com/a?b=1\",\"title\":\"Ejemplo con salto\"}]"
        );

        // Misma URL y mismo título: no reescribe ni duplica.
        assert_eq!(
            reloaded
                .add_bookmark("https://example.com/a?b=1", "Ejemplo con salto")
                .unwrap(),
            BookmarkOutcome::Unchanged
        );
        // Misma URL con otro título: actualiza sin duplicar.
        assert_eq!(
            reloaded
                .add_bookmark("https://example.com/a?b=1", "Otro")
                .unwrap(),
            BookmarkOutcome::Updated
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "https://example.com/a?b=1 | Otro\n"
        );

        // Título vacío cae a la URL.
        assert_eq!(
            reloaded
                .add_bookmark("https://example.com/", "   ")
                .unwrap(),
            BookmarkOutcome::Added
        );
        assert_eq!(
            reloaded.to_json(),
            "[{\"url\":\"https://example.com/a?b=1\",\"title\":\"Otro\"},{\"url\":\"https://example.com/\",\"title\":\"https://example.com/\"}]"
        );

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn ignora_urls_invalidas() {
        let path = temp_path("invalid");
        let _ = fs::remove_file(&path);
        let mut storage = Storage::from_file(&path);

        for (url, title) in [
            ("", "vacia"),
            ("about:blank", "blanco"),
            ("ftp://example.com/x", "ftp"),
            ("https://example.com/a b", "espacio"),
            ("https://example.com/a|b", "pipe"),
            ("http://", "sin host"),
            ("https:///ruta", "sin autoridad"),
            ("http://?q=1", "sin host query"),
            ("https://", "sin nada"),
        ] {
            assert_eq!(
                storage.add_bookmark(url, title).unwrap(),
                BookmarkOutcome::Rejected,
                "{url}"
            );
        }
        assert!(!path.exists());
    }

    #[test]
    fn deduplica_con_clave_canonica() {
        let path = temp_path("canonical");
        let _ = fs::remove_file(&path);
        let mut storage = Storage::from_file(&path);

        assert_eq!(
            storage
                .add_bookmark("HTTPS://Example.com/a", "Primero")
                .unwrap(),
            BookmarkOutcome::Added
        );
        assert_eq!(
            storage
                .add_bookmark("https://example.com/a", "Segundo")
                .unwrap(),
            BookmarkOutcome::Updated
        );
        assert_eq!(
            storage
                .add_bookmark("https://EXAMPLE.com/a", "Segundo")
                .unwrap(),
            BookmarkOutcome::Unchanged
        );
        assert_eq!(
            storage.to_json(),
            "[{\"url\":\"HTTPS://Example.com/a\",\"title\":\"Segundo\"}]"
        );

        // Ruta/query/fragment distinguen mayúsculas.
        assert_eq!(
            storage
                .add_bookmark("https://example.com/A", "Mayuscula")
                .unwrap(),
            BookmarkOutcome::Added
        );
        assert_eq!(
            storage
                .add_bookmark("https://example.com/a?Q=1", "Query")
                .unwrap(),
            BookmarkOutcome::Added
        );

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn recupera_desde_backup_y_limpia_temporales() {
        let path = temp_path("recovery");
        let bak = sidecar(&path, "bak");
        let tmp = sidecar(&path, "tmp");
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(&bak);
        let _ = fs::remove_file(&tmp);

        fs::write(&bak, "https://recuperado.test | Desde backup\n").unwrap();
        fs::write(&tmp, "contenido a medias").unwrap();

        let storage = Storage::from_file(&path);
        assert_eq!(
            storage.to_json(),
            "[{\"url\":\"https://recuperado.test\",\"title\":\"Desde backup\"}]"
        );
        assert!(path.exists());
        assert!(!bak.exists());
        assert!(!tmp.exists());

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn json_escapa_caracteres() {
        let storage = Storage {
            path: PathBuf::new(),
            bookmarks: vec![
                Bookmark {
                    url: "https://e.test/\"x\"\\y".to_string(),
                    title: "linea1\nlinea2\t\u{0001}\u{2028}".to_string(),
                },
                Bookmark {
                    url: "https://e.test/2".to_string(),
                    title: "normal".to_string(),
                },
            ],
        };
        assert_eq!(
            storage.to_json(),
            "[{\"url\":\"https://e.test/\\\"x\\\"\\\\y\",\"title\":\"linea1\\nlinea2\\t\\u0001\\u2028\"},{\"url\":\"https://e.test/2\",\"title\":\"normal\"}]"
        );
    }
}
