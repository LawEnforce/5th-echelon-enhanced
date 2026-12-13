//! BlacklistFix preferences only. No game process or files are modified by this module.
use serde::{Deserialize, Serialize};

pub const VERSION: &str = "0.1.0-dev";

/// Preference only; the native helper must recheck the game's actual allowed affinity.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AffinityMode {
    #[default]
    Auto,
    Manual,
    All,
}

impl AffinityMode {
    pub const OPTIONS: [(Self, &'static str, &'static str); 3] = [
        (Self::Auto, "auto", "Automatic (recommended)"),
        (Self::Manual, "manual", "Manual"),
        (Self::All, "all", "All available logical processors"),
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
            Self::All => "all",
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Preferences {
    pub affinity: bool,
    pub borderless: bool,
    pub affinity_mode: AffinityMode,
    pub manual_processors: usize,
}

impl Default for Preferences {
    fn default() -> Self {
        Self { affinity: false, borderless: false, affinity_mode: AffinityMode::Auto, manual_processors: 8 }
    }
}

/// Estimate available parallelism for the launcher, not the game's actual affinity mask.
pub fn available_processors() -> Option<usize> {
    std::thread::available_parallelism().ok().map(|n| n.get())
}

pub fn minimum_processors(available: usize) -> usize {
    available.min(2)
}

impl Preferences {
    pub fn effective_count(&self, available: usize) -> usize {
        if available == 0 { return 0; }
        match self.affinity_mode {
            AffinityMode::Auto => available.min(8),
            AffinityMode::Manual => self.manual_processors.clamp(minimum_processors(available), available),
            AffinityMode::All => available,
        }
    }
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
    save(&prefs)
}

pub fn set_mode(index: usize) -> Result<(), String> {
    let mode = AffinityMode::OPTIONS.get(index).ok_or("Unknown affinity mode")?.0;
    let mut prefs = load()?;
    if !prefs.affinity { return Err("CPU affinity correction is disabled".into()); }
    prefs.affinity_mode = mode;
    save(&prefs)
}

pub fn set_manual_index(index: usize) -> Result<(), String> {
    let available = available_processors().ok_or("Available processor count unknown")?;
    let count = minimum_processors(available).checked_add(index)
        .filter(|n| *n <= available).ok_or("Processor count out of range")?;
    let mut prefs = load()?;
    if !prefs.affinity || prefs.affinity_mode != AffinityMode::Manual {
        return Err("Manual affinity mode is disabled".into());
    }
    prefs.manual_processors = count;
    save(&prefs)
}

fn save(prefs: &Preferences) -> Result<(), String> {
    let p = path()?;
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let data = serde_json::to_vec_pretty(&prefs).map_err(|e| e.to_string())?;
    std::fs::write(p, data).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_preferences_migrate_without_changing_switches() {
        let p: Preferences = serde_json::from_str(r#"{"affinity":true,"borderless":true}"#).unwrap();
        assert!(p.affinity && p.borderless);
        assert_eq!(p.affinity_mode, AffinityMode::Auto);
        assert_eq!(p.manual_processors, 8);
    }

    #[test]
    fn defaults_are_opt_in() {
        let p = Preferences::default();
        assert!(!p.affinity && !p.borderless);
        assert_eq!(p.affinity_mode, AffinityMode::Auto);
    }

    #[test]
    fn counts_are_bounded() {
        let mut p = Preferences::default();
        for n in [1, 2, 4, 8, 12, 36, 128] {
            assert_eq!(p.effective_count(n), n.min(8));
        }
        p.affinity_mode = AffinityMode::Manual;
        p.manual_processors = 12;
        assert_eq!(p.effective_count(36), 12);
        assert_eq!(p.effective_count(4), 4);
        assert_eq!(p.effective_count(1), 1);
        p.manual_processors = 0;
        assert_eq!(p.effective_count(36), 2);
        p.affinity_mode = AffinityMode::All;
        assert_eq!(p.effective_count(36), 36);
        assert_eq!(p.effective_count(0), 0);
    }

    #[test]
    fn preferences_round_trip() {
        let p = Preferences { affinity: true, borderless: false, affinity_mode: AffinityMode::Manual, manual_processors: 16 };
        let restored: Preferences = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(restored.affinity && !restored.borderless);
        assert_eq!(restored.affinity_mode, AffinityMode::Manual);
        assert_eq!(restored.manual_processors, 16);
    }
}
