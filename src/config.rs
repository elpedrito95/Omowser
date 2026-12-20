use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

use crate::storage;

/// Tiempo de inactividad en segundo plano por defecto (`config.txt` lo puede cambiar).
const DEFAULT_HIBERNATION_SECS: u64 = 5 * 60;
const MAX_HIBERNATION_SECS: u64 = 365 * 24 * 60 * 60;

/// Buscadores admitidos por el overlay y la página de inicio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchEngine {
    #[default]
    DuckDuckGoLite,
    Brave,
    Google,
    Startpage,
    Mojeek,
}

impl SearchEngine {
    pub const ALL: [SearchEngine; 5] = [
        SearchEngine::DuckDuckGoLite,
        SearchEngine::Brave,
        SearchEngine::Google,
        SearchEngine::Startpage,
        SearchEngine::Mojeek,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::DuckDuckGoLite => "duckduckgo-lite",
            Self::Brave => "brave",
            Self::Google => "google",
            Self::Startpage => "startpage",
            Self::Mojeek => "mojeek",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DuckDuckGoLite => "DuckDuckGo Lite",
            Self::Brave => "Brave Search",
            Self::Google => "Google",
            Self::Startpage => "Startpage",
            Self::Mojeek => "Mojeek",
        }
    }

    pub fn template(self) -> &'static str {
        match self {
            Self::DuckDuckGoLite => "https://lite.duckduckgo.com/lite/?q=",
            Self::Brave => "https://search.brave.com/search?q=",
            Self::Google => "https://www.google.com/search?q=",
            Self::Startpage => "https://www.startpage.com/sp/search?query=",
            Self::Mojeek => "https://www.mojeek.com/search?q=",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "duckduckgo-lite" => Some(Self::DuckDuckGoLite),
            "brave" => Some(Self::Brave),
            "google" => Some(Self::Google),
            "startpage" => Some(Self::Startpage),
            "mojeek" => Some(Self::Mojeek),
            _ => None,
        }
    }
}

/// Configuración persistida en `config.txt`.
pub struct Config {
    pub hibernation_timeout: Duration,
    pub search_engine: SearchEngine,
}

impl Config {
    pub fn load() -> Self {
        let contents = fs::read_to_string(config_path()).unwrap_or_default();
        Self::parse(&contents)
    }

    fn parse(contents: &str) -> Self {
        Self {
            hibernation_timeout: parse_hibernation_timeout(contents)
                .unwrap_or_else(|| Duration::from_secs(DEFAULT_HIBERNATION_SECS)),
            search_engine: parse_search_engine(contents).unwrap_or_default(),
        }
    }

    /// Persiste el buscador en `config.txt` antes de actualizar el estado.
    pub fn set_search_engine(&mut self, engine: SearchEngine) -> io::Result<()> {
        let existing = config_path();
        let path = if existing.is_file() {
            existing
        } else {
            storage::data_dir().join("config.txt")
        };
        self.set_search_engine_at(engine, &path)
    }

    fn set_search_engine_at(&mut self, engine: SearchEngine, path: &Path) -> io::Result<()> {
        let existing = match fs::read_to_string(path) {
            Ok(contents) => Some(contents),
            Err(err) if err.kind() == io::ErrorKind::NotFound => None,
            Err(err) => return Err(err),
        };
        let contents = existing.as_deref().unwrap_or("");
        let updated = update_search_engine(contents, engine.id());
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        storage::write_atomic(path, updated.as_bytes())?;
        self.search_engine = engine;
        Ok(())
    }
}

fn config_path() -> PathBuf {
    let exe = storage::exe_dir();
    let data = storage::data_dir();
    let installed = storage::is_installed();
    if installed {
        return storage::resolve_data_file(&exe, &data, true, "config.txt", false, false);
    }
    let portable = exe.join("config.txt");
    let fallback = data.join("config.txt");
    storage::resolve_data_file(
        &exe,
        &data,
        false,
        "config.txt",
        portable.is_file(),
        fallback.is_file(),
    )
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

fn parse_search_engine(contents: &str) -> Option<SearchEngine> {
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim().eq_ignore_ascii_case("search_engine") {
            return SearchEngine::from_id(value);
        }
    }
    None
}

/// Devuelve el contenido actualizado de `config.txt` conservando BOM,
/// comentarios y demás claves; reemplaza la primera clave `search_engine`
/// y elimina duplicados, o la agrega al final si no existía.
fn update_search_engine(contents: &str, engine_id: &str) -> String {
    let (bom, body) = match contents.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", contents),
    };
    let mut out = String::new();
    out.push_str(bom);
    let mut replaced = false;

    for segment in body.split_inclusive('\n') {
        let (line, ending) = match segment.strip_suffix('\n') {
            Some(rest) => match rest.strip_suffix('\r') {
                Some(line) => (line, "\r\n"),
                None => (rest, "\n"),
            },
            None => (segment, ""),
        };
        let trimmed = line.trim();
        let is_search_key = !trimmed.is_empty()
            && !trimmed.starts_with('#')
            && trimmed
                .split_once('=')
                .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("search_engine"));

        if is_search_key {
            if !replaced {
                out.push_str("search_engine=");
                out.push_str(engine_id);
                out.push_str(if ending.is_empty() { "\n" } else { ending });
                replaced = true;
            }
        } else {
            out.push_str(segment);
        }
    }

    if !replaced {
        if !body.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("search_engine=");
        out.push_str(engine_id);
        out.push('\n');
    }
    out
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
            "omowser-config-{name}-{}-{stamp}.txt",
            std::process::id()
        ))
    }

    #[test]
    fn buscador_ida_y_vuelta() {
        for engine in SearchEngine::ALL {
            assert_eq!(SearchEngine::from_id(engine.id()), Some(engine));
        }
        assert_eq!(SearchEngine::from_id("  BRAVE "), Some(SearchEngine::Brave));
        assert_eq!(SearchEngine::from_id("desconocido"), None);
        assert_eq!(SearchEngine::default(), SearchEngine::DuckDuckGoLite);
    }

    #[test]
    fn parsea_ambas_claves() {
        let config = Config::parse("hibernation_secs=42\nsearch_engine=google\n");
        assert_eq!(config.hibernation_timeout, Duration::from_secs(42));
        assert_eq!(config.search_engine, SearchEngine::Google);

        let config = Config::parse("# comentario\nsearch_engine = MOJEEK\nhibernation_secs = 10\n");
        assert_eq!(config.hibernation_timeout, Duration::from_secs(10));
        assert_eq!(config.search_engine, SearchEngine::Mojeek);
    }

    #[test]
    fn buscador_desconocido_usa_default() {
        assert_eq!(
            Config::parse("search_engine=invalido\n").search_engine,
            SearchEngine::DuckDuckGoLite
        );
        assert_eq!(
            Config::parse("hibernation_secs=15\n").search_engine,
            SearchEngine::DuckDuckGoLite
        );
        assert_eq!(
            Config::parse("").search_engine,
            SearchEngine::DuckDuckGoLite
        );
    }

    #[test]
    fn set_search_engine_crea_archivo_si_no_existe() {
        let path = temp_path("create");
        let _ = fs::remove_file(&path);
        let mut config = Config {
            hibernation_timeout: Duration::from_secs(300),
            search_engine: SearchEngine::DuckDuckGoLite,
        };
        config
            .set_search_engine_at(SearchEngine::Brave, &path)
            .unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "search_engine=brave\n");
        assert_eq!(config.search_engine, SearchEngine::Brave);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn set_search_engine_conserva_comentarios_y_claves() {
        let path = temp_path("preserve");
        let _ = fs::remove_file(&path);
        fs::write(
            &path,
            "\u{feff}# comentario\r\nhibernation_secs=90\r\nsearch_engine=google\r\nHIBERNATION_SECS=90\r\nsearch_engine=mojeek\r\notra=1\r\n",
        )
        .unwrap();
        let mut config = Config {
            hibernation_timeout: Duration::from_secs(90),
            search_engine: SearchEngine::Google,
        };
        config
            .set_search_engine_at(SearchEngine::Brave, &path)
            .unwrap();
        assert_eq!(config.search_engine, SearchEngine::Brave);
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "\u{feff}# comentario\r\nhibernation_secs=90\r\nsearch_engine=brave\r\nHIBERNATION_SECS=90\r\notra=1\r\n"
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn set_search_engine_agrega_clave_si_falta() {
        let path = temp_path("append");
        let _ = fs::remove_file(&path);
        fs::write(&path, "# solo comentario\nhibernation_secs=60").unwrap();
        let mut config = Config {
            hibernation_timeout: Duration::from_secs(60),
            search_engine: SearchEngine::DuckDuckGoLite,
        };
        config
            .set_search_engine_at(SearchEngine::Startpage, &path)
            .unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "# solo comentario\nhibernation_secs=60\nsearch_engine=startpage\n"
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn set_search_engine_reemplaza_sin_salto_final() {
        let path = temp_path("replace");
        let _ = fs::remove_file(&path);
        fs::write(&path, "search_engine=google").unwrap();
        let mut config = Config {
            hibernation_timeout: Duration::from_secs(300),
            search_engine: SearchEngine::Google,
        };
        config
            .set_search_engine_at(SearchEngine::Brave, &path)
            .unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "search_engine=brave\n");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn error_de_escritura_deja_estado_intacto() {
        let blocker = temp_path("blocker");
        let _ = fs::remove_file(&blocker);
        fs::write(&blocker, "archivo, no carpeta").unwrap();
        let path = blocker.join("config.txt");
        let mut config = Config {
            hibernation_timeout: Duration::from_secs(300),
            search_engine: SearchEngine::Google,
        };
        assert!(
            config
                .set_search_engine_at(SearchEngine::Brave, &path)
                .is_err()
        );
        assert_eq!(config.search_engine, SearchEngine::Google);
        let _ = fs::remove_file(&blocker);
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
