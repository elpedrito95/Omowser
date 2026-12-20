use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// Comentario que precede a un marcador fijado en `bookmarks.txt`.
const PINNED_MARKER: &str = "# omowser:pinned";

/// Marca junto al ejecutable que activa el modo instalado (Inno Setup).
pub(crate) const INSTALLED_MARKER: &str = "installed.marker";

/// Marcador individual persistido como `URL | Título`, precedido por
/// `PINNED_MARKER` cuando está fijado.
#[derive(Clone)]
struct Bookmark {
    url: String,
    title: String,
    pinned: bool,
}

/// Resultado de intentar guardar un marcador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkOutcome {
    Added,
    Updated,
    Unchanged,
    Rejected,
}

/// Resultado de fijar, desfijar o eliminar un marcador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookmarkEditOutcome {
    Deleted,
    Pinned,
    Unpinned,
    Unchanged,
    NotFound,
    Rejected,
}

/// Cambio aplicado a un marcador y URL que debe quedar seleccionada en el overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkEditResult {
    pub outcome: BookmarkEditOutcome,
    pub selected_url: Option<String>,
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

/// `true` si existe `installed.marker` junto al ejecutable.
pub fn is_installed() -> bool {
    exe_dir().join(INSTALLED_MARKER).is_file()
}

/// Base de datos del usuario: `%LOCALAPPDATA%` (o temporal si falta).
fn local_appdata_base() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

/// Resuelve la carpeta de datos sin tocar el disco.
/// En modo instalado siempre usa `%LOCALAPPDATA%\Omowser`; en modo portable
/// usa la carpeta del ejecutable si permite escribir, o el fallback si no.
pub(crate) fn resolve_data_dir(
    exe_dir: &Path,
    marca_existe: bool,
    local_appdata: &Path,
    carpeta_escribible: bool,
) -> PathBuf {
    if marca_existe || !carpeta_escribible {
        local_appdata.join("Omowser")
    } else {
        exe_dir.to_path_buf()
    }
}

/// Resuelve la carpeta del perfil WebView2 sin tocar el disco.
/// En modo instalado siempre usa `data_dir/WebView2`; sin marca conserva la
/// prioridad portable (perfil legado, `WebView2` junto al exe si es escribible
/// o fallback en la carpeta de datos).
pub(crate) fn resolve_profile_dir(
    exe_dir: &Path,
    exe_name: &str,
    marca_existe: bool,
    local_appdata: &Path,
    carpeta_escribible: bool,
    perfil_legado_existe: bool,
    perfil_portable_existe: bool,
) -> PathBuf {
    let data = local_appdata.join("Omowser");
    if marca_existe {
        return data.join("WebView2");
    }
    if perfil_legado_existe {
        return exe_dir.join(format!("{exe_name}.WebView2"));
    }
    let portable = exe_dir.join("WebView2");
    if perfil_portable_existe || carpeta_escribible {
        return portable;
    }
    data.join("WebView2")
}

/// Ubicación de un archivo de datos (`config.txt`, `home.html`, `blocklist.txt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DataFileLocation {
    Portable,
    Data,
    Missing,
}

/// Decide dónde buscar o escribir un archivo de datos sin tocar el disco.
/// En modo instalado no consulta la carpeta del ejecutable.
pub(crate) fn locate_data_file(
    marca_existe: bool,
    portable_existe: bool,
    data_existe: bool,
) -> DataFileLocation {
    if marca_existe {
        return DataFileLocation::Data;
    }
    if portable_existe {
        DataFileLocation::Portable
    } else if data_existe {
        DataFileLocation::Data
    } else {
        DataFileLocation::Missing
    }
}

/// Ruta de un archivo de datos como `config.txt`: en modo instalado siempre
/// dentro de `data_dir`; sin marca prefiere el archivo junto al ejecutable,
/// luego el de datos y, si no existe ninguno, conserva el fallback al portable.
pub(crate) fn resolve_data_file(
    exe_dir: &Path,
    data_dir: &Path,
    marca_existe: bool,
    name: &str,
    portable_exists: bool,
    data_exists: bool,
) -> PathBuf {
    match locate_data_file(marca_existe, portable_exists, data_exists) {
        DataFileLocation::Portable | DataFileLocation::Missing => exe_dir.join(name),
        DataFileLocation::Data => data_dir.join(name),
    }
}

/// Ruta de `home.html`: en modo instalado siempre en `data_dir`; sin marca usa
/// el archivo junto al ejecutable si existe y, si no, el de `data_dir`.
pub(crate) fn resolve_home_file(
    exe_dir: &Path,
    data_dir: &Path,
    marca_existe: bool,
    portable_exists: bool,
    data_exists: bool,
) -> PathBuf {
    match locate_data_file(marca_existe, portable_exists, data_exists) {
        DataFileLocation::Portable => exe_dir.join("home.html"),
        DataFileLocation::Data | DataFileLocation::Missing => data_dir.join("home.html"),
    }
}

/// Ruta de `blocklist.txt`: `None` si el archivo no existe.
pub(crate) fn resolve_blocklist_file(
    exe_dir: &Path,
    data_dir: &Path,
    marca_existe: bool,
    portable_exists: bool,
    data_exists: bool,
) -> Option<PathBuf> {
    match locate_data_file(marca_existe, portable_exists, data_exists) {
        DataFileLocation::Portable => Some(exe_dir.join("blocklist.txt")),
        DataFileLocation::Data if data_exists => Some(data_dir.join("blocklist.txt")),
        DataFileLocation::Data | DataFileLocation::Missing => None,
    }
}

/// Carpeta de datos de la app: en modo instalado siempre
/// `%LOCALAPPDATA%\Omowser`; en modo portable, junto al ejecutable si se puede
/// escribir; si no (p. ej. Program Files), `%LOCALAPPDATA%\Omowser`.
pub fn data_dir() -> PathBuf {
    let exe = exe_dir();
    let installed = is_installed();
    let writable = !installed && is_dir_writable(&exe);
    let dir = resolve_data_dir(&exe, installed, &local_appdata_base(), writable);
    if !installed && writable {
        return dir;
    }
    if let Err(err) = fs::create_dir_all(&dir) {
        eprintln!("No se pudo crear la carpeta de datos: {err}");
    }
    dir
}

/// Carpeta del perfil de WebView2. En modo instalado vive siempre en
/// `%LOCALAPPDATA%\Omowser\WebView2`; en modo portable respeta un perfil ya
/// existente junto al ejecutable (incluido el nombre legado
/// `omowser.exe.WebView2`).
pub fn profile_dir() -> PathBuf {
    let exe = exe_dir();
    let installed = is_installed();
    let exe_name = std::env::current_exe()
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "omowser.exe".to_string());
    let base = local_appdata_base();

    if installed {
        // Modo instalado: no se consulta la prueba de escritura ni perfiles
        // junto al ejecutable, solo la marca de instalación.
        return resolve_profile_dir(&exe, &exe_name, true, &base, false, false, false);
    }

    let legacy = exe.join(format!("{exe_name}.WebView2")).is_dir();
    let portable = exe.join("WebView2").is_dir();
    let writable = is_dir_writable(&exe);
    resolve_profile_dir(&exe, &exe_name, false, &base, writable, legacy, portable)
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
                self.bookmarks.push(Bookmark {
                    url,
                    title,
                    pinned: false,
                });
                if let Err(err) = self.persist() {
                    self.bookmarks.pop();
                    return Err(err);
                }
                Ok(BookmarkOutcome::Added)
            }
        }
    }

    /// Elimina el marcador con esa URL canónica y devuelve el que queda
    /// seleccionado: el que ocupa su lugar o el anterior si era el último.
    pub fn remove_bookmark(&mut self, url: &str) -> io::Result<BookmarkEditResult> {
        let Some(url) = normalize_url(url) else {
            return Ok(BookmarkEditResult {
                outcome: BookmarkEditOutcome::Rejected,
                selected_url: None,
            });
        };
        let key = canonical_url(&url);
        let Some(index) = self
            .bookmarks
            .iter()
            .position(|bookmark| canonical_url(&bookmark.url) == key)
        else {
            return Ok(BookmarkEditResult {
                outcome: BookmarkEditOutcome::NotFound,
                selected_url: None,
            });
        };

        let removed = self.bookmarks.remove(index);
        if let Err(err) = self.persist() {
            self.bookmarks.insert(index, removed);
            return Err(err);
        }
        let selected_url = self
            .bookmarks
            .get(index)
            .or_else(|| self.bookmarks.last())
            .map(|bookmark| bookmark.url.clone());
        Ok(BookmarkEditResult {
            outcome: BookmarkEditOutcome::Deleted,
            selected_url,
        })
    }

    /// Fija un marcador en la primera posición o lo desfija al comienzo de
    /// los no fijados. Persiste el nuevo orden antes de confirmar el cambio.
    pub fn set_pinned(&mut self, url: &str, pinned: bool) -> io::Result<BookmarkEditResult> {
        let Some(url) = normalize_url(url) else {
            return Ok(BookmarkEditResult {
                outcome: BookmarkEditOutcome::Rejected,
                selected_url: None,
            });
        };
        let key = canonical_url(&url);
        let Some(index) = self
            .bookmarks
            .iter()
            .position(|bookmark| canonical_url(&bookmark.url) == key)
        else {
            return Ok(BookmarkEditResult {
                outcome: BookmarkEditOutcome::NotFound,
                selected_url: None,
            });
        };
        if self.bookmarks[index].pinned == pinned {
            return Ok(BookmarkEditResult {
                outcome: BookmarkEditOutcome::Unchanged,
                selected_url: Some(self.bookmarks[index].url.clone()),
            });
        }

        let mut bookmark = self.bookmarks.remove(index);
        bookmark.pinned = pinned;
        let target = if pinned {
            0
        } else {
            self.bookmarks
                .iter()
                .filter(|bookmark| bookmark.pinned)
                .count()
        };
        self.bookmarks.insert(target, bookmark);
        if let Err(err) = self.persist() {
            let mut bookmark = self.bookmarks.remove(target);
            bookmark.pinned = !pinned;
            self.bookmarks.insert(index, bookmark);
            return Err(err);
        }
        Ok(BookmarkEditResult {
            outcome: if pinned {
                BookmarkEditOutcome::Pinned
            } else {
                BookmarkEditOutcome::Unpinned
            },
            selected_url: Some(self.bookmarks[target].url.clone()),
        })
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
            out.push_str("\",\"pinned\":");
            out.push_str(if bookmark.pinned { "true" } else { "false" });
            out.push('}');
        }
        out.push(']');
        out
    }
}

/// Devuelve `value` como literal de cadena JSON.
pub fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    push_json_string(&mut out, value);
    out.push('"');
    out
}

fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_os_string();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

/// Escritura recuperable: tmp + `sync_all`, backup del principal y rename final.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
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
    let mut pending_pinned = false;

    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line == PINNED_MARKER {
            pending_pinned = true;
            continue;
        }
        if line.starts_with('#') {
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
        let pinned = pending_pinned;
        pending_pinned = false;
        let key = canonical_url(&url);

        match bookmarks
            .iter_mut()
            .find(|bookmark| canonical_url(&bookmark.url) == key)
        {
            Some(existing) => {
                existing.title = title;
                existing.pinned = pinned;
            }
            None => bookmarks.push(Bookmark { url, title, pinned }),
        }
    }

    // Invariante de la lista: los fijados siempre van primero, en orden estable.
    bookmarks.sort_by_key(|bookmark| !bookmark.pinned);
    bookmarks
}

fn serialize_bookmarks(bookmarks: &[Bookmark]) -> String {
    let mut out = String::new();
    for bookmark in bookmarks {
        if bookmark.pinned {
            out.push_str(PINNED_MARKER);
            out.push('\n');
        }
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
        assert!(!bookmarks[0].pinned);
        assert_eq!(bookmarks[1].url, "https://b.test/x");
        assert_eq!(bookmarks[1].title, "B | con pipe");
        assert!(!bookmarks[1].pinned);
    }

    #[test]
    fn carga_fijados_primero_y_omite_marca_huerfana() {
        let bookmarks = parse_bookmarks(
            "https://u1.test | U1\n\
             # omowser:pinned\n\
             https://p1.test | P1 | con pipe\n\
             # omowser:pinned\n\
             https://p2.test | P2\n\
             https://u2.test | U2\n\
             # omowser:pinned\n",
        );
        let urls_and_state: Vec<_> = bookmarks
            .iter()
            .map(|bookmark| (bookmark.url.as_str(), bookmark.pinned))
            .collect();
        assert_eq!(
            urls_and_state,
            vec![
                ("https://p1.test", true),
                ("https://p2.test", true),
                ("https://u1.test", false),
                ("https://u2.test", false),
            ]
        );
        assert_eq!(bookmarks[0].title, "P1 | con pipe");
    }

    #[test]
    fn duplicado_mas_reciente_actualiza_estado_fijado() {
        let bookmarks = parse_bookmarks(
            "# omowser:pinned\n\
             https://a.test | Fijado\n\
             https://a.test | Sin fijar\n\
             https://b.test | B\n\
             # omowser:pinned\n\
             https://b.test | B fijado\n",
        );
        assert_eq!(bookmarks.len(), 2);
        assert_eq!(bookmarks[0].url, "https://b.test");
        assert_eq!(bookmarks[0].title, "B fijado");
        assert!(bookmarks[0].pinned);
        assert_eq!(bookmarks[1].url, "https://a.test");
        assert_eq!(bookmarks[1].title, "Sin fijar");
        assert!(!bookmarks[1].pinned);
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
            "[{\"url\":\"https://example.com/a?b=1\",\"title\":\"Ejemplo con salto\",\"pinned\":false}]"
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
            "[{\"url\":\"https://example.com/a?b=1\",\"title\":\"Otro\",\"pinned\":false},{\"url\":\"https://example.com/\",\"title\":\"https://example.com/\",\"pinned\":false}]"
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
            "[{\"url\":\"HTTPS://Example.com/a\",\"title\":\"Segundo\",\"pinned\":false}]"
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
            "[{\"url\":\"https://recuperado.test\",\"title\":\"Desde backup\",\"pinned\":false}]"
        );
        assert!(path.exists());
        assert!(!bak.exists());
        assert!(!tmp.exists());

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn fijar_y_desfijar_reordena_y_persiste() {
        let path = temp_path("pin");
        let _ = fs::remove_file(&path);
        let mut storage = Storage::from_file(&path);
        for (url, title) in [
            ("https://a.test", "A"),
            ("https://b.test", "B"),
            ("https://c.test", "C"),
        ] {
            assert_eq!(
                storage.add_bookmark(url, title).unwrap(),
                BookmarkOutcome::Added
            );
        }

        assert_eq!(
            storage.set_pinned("https://b.test", true).unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::Pinned,
                selected_url: Some("https://b.test".to_string()),
            }
        );
        assert_eq!(
            storage.set_pinned("https://c.test", true).unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::Pinned,
                selected_url: Some("https://c.test".to_string()),
            }
        );
        assert_eq!(
            storage.to_json(),
            "[{\"url\":\"https://c.test\",\"title\":\"C\",\"pinned\":true},{\"url\":\"https://b.test\",\"title\":\"B\",\"pinned\":true},{\"url\":\"https://a.test\",\"title\":\"A\",\"pinned\":false}]"
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "# omowser:pinned\nhttps://c.test | C\n# omowser:pinned\nhttps://b.test | B\nhttps://a.test | A\n"
        );
        assert_eq!(
            storage.set_pinned("https://c.test", true).unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::Unchanged,
                selected_url: Some("https://c.test".to_string()),
            }
        );

        let mut reloaded = Storage::from_file(&path);
        assert_eq!(reloaded.to_json(), storage.to_json());
        assert_eq!(
            reloaded.set_pinned("https://c.test", false).unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::Unpinned,
                selected_url: Some("https://c.test".to_string()),
            }
        );
        assert_eq!(
            reloaded.to_json(),
            "[{\"url\":\"https://b.test\",\"title\":\"B\",\"pinned\":true},{\"url\":\"https://c.test\",\"title\":\"C\",\"pinned\":false},{\"url\":\"https://a.test\",\"title\":\"A\",\"pinned\":false}]"
        );

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn actualizar_titulo_conserva_fijado_y_orden() {
        let path = temp_path("pin-update");
        let _ = fs::remove_file(&path);
        let mut storage = Storage::from_file(&path);
        assert_eq!(
            storage.add_bookmark("https://a.test", "A").unwrap(),
            BookmarkOutcome::Added
        );
        assert_eq!(
            storage.add_bookmark("https://b.test", "B").unwrap(),
            BookmarkOutcome::Added
        );
        assert_eq!(
            storage.set_pinned("https://b.test", true).unwrap().outcome,
            BookmarkEditOutcome::Pinned
        );
        assert_eq!(
            storage
                .add_bookmark("https://b.test", "B actualizado")
                .unwrap(),
            BookmarkOutcome::Updated
        );
        assert_eq!(
            storage.add_bookmark("https://c.test", "C").unwrap(),
            BookmarkOutcome::Added
        );
        assert_eq!(
            storage.to_json(),
            "[{\"url\":\"https://b.test\",\"title\":\"B actualizado\",\"pinned\":true},{\"url\":\"https://a.test\",\"title\":\"A\",\"pinned\":false},{\"url\":\"https://c.test\",\"title\":\"C\",\"pinned\":false}]"
        );

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn eliminar_marcador_actualiza_lista_y_seleccion() {
        let path = temp_path("remove");
        let _ = fs::remove_file(&path);
        let mut storage = Storage::from_file(&path);
        for (url, title) in [
            ("https://a.test", "A"),
            ("https://b.test", "B"),
            ("https://c.test", "C"),
        ] {
            assert_eq!(
                storage.add_bookmark(url, title).unwrap(),
                BookmarkOutcome::Added
            );
        }

        assert_eq!(
            storage.remove_bookmark("https://b.test").unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::Deleted,
                selected_url: Some("https://c.test".to_string()),
            }
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "https://a.test | A\nhttps://c.test | C\n"
        );
        assert_eq!(
            storage.remove_bookmark("https://c.test").unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::Deleted,
                selected_url: Some("https://a.test".to_string()),
            }
        );
        assert_eq!(
            storage.remove_bookmark("https://no-existe.test").unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::NotFound,
                selected_url: None,
            }
        );
        assert_eq!(
            storage.remove_bookmark("about:blank").unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::Rejected,
                selected_url: None,
            }
        );
        assert_eq!(
            storage.remove_bookmark("https://a.test").unwrap(),
            BookmarkEditResult {
                outcome: BookmarkEditOutcome::Deleted,
                selected_url: None,
            }
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "");
        assert_eq!(Storage::from_file(&path).to_json(), "[]");

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn fallo_de_escritura_revierte_cambios() {
        let blocker = temp_path("blocker");
        let _ = fs::remove_file(&blocker);
        fs::write(&blocker, "archivo, no carpeta").unwrap();
        let path = blocker.join("bookmarks.txt");
        let mut storage = Storage {
            path,
            bookmarks: vec![
                Bookmark {
                    url: "https://a.test".to_string(),
                    title: "A".to_string(),
                    pinned: true,
                },
                Bookmark {
                    url: "https://b.test".to_string(),
                    title: "B".to_string(),
                    pinned: false,
                },
            ],
        };
        let before = storage.to_json();

        assert!(storage.set_pinned("https://b.test", true).is_err());
        assert_eq!(storage.to_json(), before);
        assert!(storage.remove_bookmark("https://a.test").is_err());
        assert_eq!(storage.to_json(), before);

        let _ = fs::remove_file(&blocker);
    }

    #[test]
    fn json_escapa_caracteres() {
        let storage = Storage {
            path: PathBuf::new(),
            bookmarks: vec![
                Bookmark {
                    url: "https://e.test/\"x\"\\y".to_string(),
                    title: "linea1\nlinea2\t\u{0001}\u{2028}".to_string(),
                    pinned: true,
                },
                Bookmark {
                    url: "https://e.test/2".to_string(),
                    title: "normal".to_string(),
                    pinned: false,
                },
            ],
        };
        assert_eq!(
            storage.to_json(),
            "[{\"url\":\"https://e.test/\\\"x\\\"\\\\y\",\"title\":\"linea1\\nlinea2\\t\\u0001\\u2028\",\"pinned\":true},{\"url\":\"https://e.test/2\",\"title\":\"normal\",\"pinned\":false}]"
        );
        assert_eq!(json_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }

    #[test]
    fn modo_instalado_ignora_archivos_y_perfiles_portables() {
        let exe = Path::new(r"C:\Program Files\Omowser");
        let local = Path::new(r"C:\Users\Pedro\AppData\Local");
        let data = local.join("Omowser");

        // La marca gana aunque la carpeta del exe sea escribible y existan
        // archivos y perfiles portables.
        assert_eq!(resolve_data_dir(exe, true, local, true), data);
        assert_eq!(
            resolve_profile_dir(exe, "omowser.exe", true, local, true, true, true),
            data.join("WebView2")
        );
        assert_eq!(
            resolve_data_file(exe, &data, true, "config.txt", true, true),
            data.join("config.txt")
        );
        assert_eq!(
            resolve_data_file(exe, &data, true, "config.txt", true, false),
            data.join("config.txt")
        );
        assert_eq!(
            resolve_home_file(exe, &data, true, true, true),
            data.join("home.html")
        );
        assert_eq!(
            resolve_blocklist_file(exe, &data, true, true, true),
            Some(data.join("blocklist.txt"))
        );
        assert_eq!(resolve_blocklist_file(exe, &data, true, true, false), None);
    }

    #[test]
    fn modo_portable_conserva_rutas_actuales() {
        let exe = Path::new(r"C:\Program Files\Omowser");
        let local = Path::new(r"C:\Users\Pedro\AppData\Local");
        let data = local.join("Omowser");

        // Carpeta del ejecutable escribible: todo junto al exe.
        assert_eq!(resolve_data_dir(exe, false, local, true), exe);
        // Carpeta no escribible: fallback a datos.
        assert_eq!(resolve_data_dir(exe, false, local, false), data);

        // Perfil: legado > WebView2 portable > WebView2 escribible > datos.
        assert_eq!(
            resolve_profile_dir(exe, "omowser.exe", false, local, false, true, true),
            exe.join("omowser.exe.WebView2")
        );
        assert_eq!(
            resolve_profile_dir(exe, "omowser.exe", false, local, true, false, true),
            exe.join("WebView2")
        );
        assert_eq!(
            resolve_profile_dir(exe, "omowser.exe", false, local, true, false, false),
            exe.join("WebView2")
        );
        assert_eq!(
            resolve_profile_dir(exe, "omowser.exe", false, local, false, false, false),
            data.join("WebView2")
        );

        // Archivos: junto al exe si existe, luego datos y fallback de
        // `config.txt` al portable cuando no existe ninguno.
        assert_eq!(
            resolve_data_file(exe, &data, false, "config.txt", true, true),
            exe.join("config.txt")
        );
        assert_eq!(
            resolve_data_file(exe, &data, false, "config.txt", false, true),
            data.join("config.txt")
        );
        assert_eq!(
            resolve_data_file(exe, &data, false, "config.txt", false, false),
            exe.join("config.txt")
        );
        // Inicio: portable si existe; si no, datos aunque falte por crear.
        assert_eq!(
            resolve_home_file(exe, &data, false, true, true),
            exe.join("home.html")
        );
        assert_eq!(
            resolve_home_file(exe, &data, false, false, true),
            data.join("home.html")
        );
        assert_eq!(
            resolve_home_file(exe, &data, false, false, false),
            data.join("home.html")
        );
        // Blocklist: solo si existe.
        assert_eq!(
            resolve_blocklist_file(exe, &data, false, true, true),
            Some(exe.join("blocklist.txt"))
        );
        assert_eq!(
            resolve_blocklist_file(exe, &data, false, false, true),
            Some(data.join("blocklist.txt"))
        );
        assert_eq!(
            resolve_blocklist_file(exe, &data, false, false, false),
            None
        );
    }

    #[test]
    fn sin_marca_no_se_fuerza_modo_instalado() {
        let exe = Path::new(r"C:\Apps\Omowser");
        let local = Path::new(r"C:\Users\Pedro\AppData\Local");
        let data = local.join("Omowser");
        assert_eq!(resolve_data_dir(exe, false, local, true), exe);
        assert_eq!(
            resolve_data_file(exe, &data, false, "config.txt", true, false),
            exe.join("config.txt")
        );
        assert_eq!(
            resolve_profile_dir(exe, "omowser.exe", false, local, true, false, true),
            exe.join("WebView2")
        );
    }
}
