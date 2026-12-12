//! BlacklistFix preferences only. No game process or files are modified by this module.
use serde::{Deserialize, Serialize};

pub const VERSION: &str = "0.1.0-dev";

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub affinity: bool,
    pub borderless: bool,
}

fn path() -> Result<std::path::PathBuf, String> {
    setup::app_data_dir().map(|d| d.join("blacklistfix-preferences.json"))
        .ok_or_else(|| "Application data folder unavailable".to_owned())
}

pub fn load() -> Result<Preferences, String> {
    match std::fs::read_to_string(path()?) {
        Ok(data) => serde_json::from_str(&data).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn set(id: &str, on: bool) -> Result<(), String> {
    let mut prefs = load()?;
    match id {
        "blacklistfix:affinity" => prefs.affinity = on,
        "blacklistfix:borderless" => prefs.borderless = on,
        _ => return Err("Unknown BlacklistFix option".into()),
    }
    let p = path()?;
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let data = serde_json::to_vec_pretty(&prefs).map_err(|e| e.to_string())?;
    std::fs::write(p, data).map_err(|e| e.to_string())
}
