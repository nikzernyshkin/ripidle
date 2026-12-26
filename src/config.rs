use serde::Deserialize;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const DEFAULT_CONFIG: &str = include_str!("default_config.toml");

pub fn check() -> io::Result<PathBuf> {
    let home = env::var("HOME")
        .map_err(|e| io::Error::new(io::ErrorKind::NotFound, format!("HOME не найден: {e}")))?;

    let mut config_dir = PathBuf::from(home);
    config_dir.push(".config/ripidle");

    if !config_dir.is_dir() {
        println!("Catalog does not exist, trying to create");
        fs::create_dir_all(&config_dir)?;
    }

    let config_file = config_dir.join("config.toml");

    let needs_default = match fs::metadata(&config_file) {
        Ok(meta) => meta.len() == 0,
        Err(e) if e.kind() == io::ErrorKind::NotFound => true,
        Err(e) => return Err(e),
    };

    if needs_default {
        println!("Config is empty or does not exist, trying to create");
        fs::write(&config_file, DEFAULT_CONFIG)?;
    }

    Ok(config_file)
}

pub fn resolve(custom: &str) -> io::Result<PathBuf> {
    let expanded = shellexpand::full(&custom).map_err(|e| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("e: {}: {}", e.var_name, e.cause),
        )
    })?;
    Ok(PathBuf::from(expanded.into_owned()))
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub general: General,
    #[serde(default)]
    pub rule: Vec<Rule>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct General {
    pub before_sleep: Option<String>,
    pub after_sleep: Option<String>,
    #[serde(default)]
    pub ignore_dbus_inhibit: bool,
}

#[derive(Debug, Deserialize)]
pub struct Rule {
    pub name: Option<String>,
    pub timeout: u64,
    pub on_timeout: String,
    pub on_resume: Option<String>,
}

pub fn load(path: &Path) -> Result<Config, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("{e}"))?;
    let parsed: Config = toml::from_str(&content).map_err(|e| format!("{e}"))?;
    Ok(parsed)
}
