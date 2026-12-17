use std::{
    fs, io,
    path::PathBuf,
};

/// Marcador individual persistido como `URL | Título`.
#[derive(Clone)]
struct Bookmark {
    url: String,
    title: String,
}

/// Persistencia local de marcadores en `bookmarks.txt`, junto al ejecutable.
pub struct Storage {
    path: PathBuf,
    bookmarks: Vec<Bookmark>,
}

impl Storage {
    /// Carga `bookmarks.txt` desde la carpeta del ejecutable.
    /// Si el archivo no existe, se parte de una lista vacía.
    pub fn load_from_exe_dir() -> Self {
        let path = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("bookmarks.txt")))
            .unwrap_or_else(|| PathBuf::from("bookmarks.txt"));
        Self::from_file(path)
    }

    fn from_file(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let bookmarks = fs::read_to_string(&path)
            .map(|contents| parse_bookmarks(&contents))
            .unwrap_or_default();
        Self { path, bookmarks }
    }

    /// Agrega un marcador o actualiza el título si la URL ya estaba guardada.
    /// Devuelve `Ok(true)` si el archivo cambió y `Ok(false)` si no había nada
    /// nuevo que persistir (o la URL no es http/https).
    pub fn add_bookmark(&mut self, url: &str, title: &str) -> io::Result<bool> {
        let Some(url) = normalize_url(url) else {
            return Ok(false);
        };
        let title = normalize_title(title, &url);

        let mut bookmarks = self.bookmarks.clone();
        let changed = match bookmarks.iter_mut().find(|bookmark| bookmark.url == url) {
            Some(existing) => {
                if existing.title == title {
                    false
                } else {
                    existing.title = title;
                    true
                }
            }
            None => {
                bookmarks.push(Bookmark { url, title });
                true
            }
        };

        if !changed {
            return Ok(false);
        }

        fs::write(&self.path, serialize_bookmarks(&bookmarks))?;
        self.bookmarks = bookmarks;
        Ok(true)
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

        match bookmarks.iter_mut().find(|bookmark| bookmark.url == url) {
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

/// Acepta solo URLs web de una sola línea.
fn normalize_url(raw: &str) -> Option<String> {
    let url = raw.trim();
    if url.is_empty() || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return None;
    }
    let (scheme, _) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }
    Some(url.to_string())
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
        assert!(storage.add_bookmark("https://example.com/a?b=1", "Ejemplo  con\nsalto").unwrap());

        let saved = fs::read_to_string(&path).unwrap();
        assert_eq!(
            saved,
            "https://example.com/a?b=1 | Ejemplo con salto\n"
        );

        let mut reloaded = Storage::from_file(&path);
        assert_eq!(reloaded.to_json(), storage.to_json());
        assert_eq!(
            reloaded.to_json(),
            "[{\"url\":\"https://example.com/a?b=1\",\"title\":\"Ejemplo con salto\"}]"
        );

        // Misma URL y mismo título: no reescribe ni duplica.
        assert!(!reloaded.add_bookmark("https://example.com/a?b=1", "Ejemplo con salto").unwrap());
        // Misma URL con otro título: actualiza sin duplicar.
        assert!(reloaded.add_bookmark("https://example.com/a?b=1", "Otro").unwrap());
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "https://example.com/a?b=1 | Otro\n"
        );

        // Título vacío cae a la URL.
        assert!(reloaded.add_bookmark("https://example.com/", "   ").unwrap());
        assert_eq!(
            reloaded.to_json(),
            "[{\"url\":\"https://example.com/a?b=1\",\"title\":\"Otro\"},{\"url\":\"https://example.com/\",\"title\":\"https://example.com/\"}]"
        );

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn ignora_urls_no_web() {
        let path = temp_path("invalid");
        let _ = fs::remove_file(&path);
        let mut storage = Storage::from_file(&path);

        assert!(!storage.add_bookmark("", "vacia").unwrap());
        assert!(!storage.add_bookmark("about:blank", "blanco").unwrap());
        assert!(!storage.add_bookmark("ftp://example.com/x", "ftp").unwrap());
        assert!(!storage.add_bookmark("https://example.com/a b", "espacio").unwrap());
        assert!(!path.exists());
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
