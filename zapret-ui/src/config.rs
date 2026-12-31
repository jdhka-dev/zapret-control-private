use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

const CONFIG_FILENAME: &str = "zapret_gui_config.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CachedScanResult {
    pub status: String,
    pub passed: usize,
    pub total: usize,
    pub avg_ping_ms: Option<f64>,
    pub discord_ok: Option<bool>,
    pub youtube_ok: Option<bool>,
    pub error_msg: String,
}

impl Default for CachedScanResult {
    fn default() -> Self {
        Self {
            status: "pending".to_string(),
            passed: 0,
            total: 0,
            avg_ping_ms: None,
            discord_ok: None,
            youtube_ok: None,
            error_msg: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub zapret_dir: String,
    pub last_strategy: String,
    pub minimize_to_tray: bool,
    pub auto_start_zapret: bool,
    pub watchdog_enabled: bool,
    pub unlock_all_sites_applied: bool,
    pub scan_results: HashMap<String, CachedScanResult>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            zapret_dir: String::new(),
            last_strategy: "general.bat".to_string(),
            minimize_to_tray: true,
            auto_start_zapret: false,
            watchdog_enabled: false,
            unlock_all_sites_applied: false,
            scan_results: HashMap::new(),
        }
    }
}

pub struct ConfigStore {
    path: PathBuf,
    read_only: bool,
    pub warning: Option<String>,
}

impl ConfigStore {
    pub fn open() -> (Self, AppConfig) {
        Self::open_at(crate::backend::get_app_base_dir().join(CONFIG_FILENAME))
    }

    fn open_at(path: PathBuf) -> (Self, AppConfig) {
        let result = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(AppConfig::default()),
            Err(e) => Err(e),
        };
        let warning = result.as_ref().err().map(|e| format!(
            "Не удалось прочитать {} ({e}). Сохранение отключено. Исправьте файл и перезапустите программу.",
            path.display()
        ));
        let store = Self { path, read_only: warning.is_some(), warning };
        (store, result.unwrap_or_default())
    }

    pub fn save(&mut self, config: &AppConfig) {
        if self.read_only {
            return;
        }
        self.warning = self.write(config).err().map(|e| {
            format!("Не удалось сохранить настройки в {} ({e})", self.path.display())
        });
    }

    fn write(&self, config: &AppConfig) -> io::Result<()> {
        let dir = self.path.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "Некорректный путь настроек")
        })?;
        let mut file = NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(&mut file, config)?;
        file.flush()?;
        file.as_file().sync_all()?;
        file.persist(&self.path).map_err(|e| e.error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_run_and_replacement() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(CONFIG_FILENAME);
        let (mut store, mut config) = ConfigStore::open_at(path.clone());
        assert!(store.warning.is_none());
        store.save(&config);
        assert!(path.exists());
        config.last_strategy = "тест.bat".into();
        store.save(&config);
        assert!(store.warning.is_none());
        assert_eq!(ConfigStore::open_at(path).1.last_strategy, config.last_strategy);
    }

    #[test]
    fn malformed_file_survives_automatic_save() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(CONFIG_FILENAME);
        fs::write(&path, b"{").unwrap();
        let (mut store, config) = ConfigStore::open_at(path.clone());
        store.save(&config);
        assert!(store.warning.is_some());
        assert_eq!(fs::read(path).unwrap(), b"{");
    }

    #[test]
    fn save_recovers_when_directory_becomes_available() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("settings");
        let (mut store, config) = ConfigStore::open_at(folder.join(CONFIG_FILENAME));
        store.save(&config);
        assert!(store.warning.is_some());
        fs::create_dir(folder).unwrap();
        store.save(&config);
        assert!(store.warning.is_none());
    }
}
