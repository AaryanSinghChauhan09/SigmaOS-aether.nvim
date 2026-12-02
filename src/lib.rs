// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-aether.nvim: Neovim plugin manager component.
//!
//! Plugin management with lazy loading, configuration, theme support,
//! and installation tracking.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PluginSource {
    GitHub,
    Git,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LoadType {
    Start,
    Lazy,
    Filetype,
    Cmd,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub repository: String,
    pub branch: String,
    pub source: PluginSource,
    pub load_type: LoadType,
    pub enabled: bool,
    pub config: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub background: String,
    pub foreground: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InstallEvent {
    pub id: String,
    pub plugin_id: String,
    pub action: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AetherNvimError {
    EmptyPluginName,
    EmptyRepository,
    DuplicatePlugin(String),
    PluginNotFound(String),
    EmptyThemeName,
    DuplicateTheme(String),
    ThemeNotFound(String),
}

impl fmt::Display for AetherNvimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPluginName => write!(f, "plugin name must not be empty"),
            Self::EmptyRepository => write!(f, "repository must not be empty"),
            Self::DuplicatePlugin(id) => write!(f, "duplicate plugin {id}"),
            Self::PluginNotFound(id) => write!(f, "plugin not found {id}"),
            Self::EmptyThemeName => write!(f, "theme name must not be empty"),
            Self::DuplicateTheme(id) => write!(f, "duplicate theme {id}"),
            Self::ThemeNotFound(id) => write!(f, "theme not found {id}"),
        }
    }
}

impl std::error::Error for AetherNvimError {}

pub struct AetherNvim {
    plugins: BTreeMap<String, Plugin>,
    themes: BTreeMap<String, Theme>,
    install_events: Vec<InstallEvent>,
}

impl AetherNvim {
    pub fn new() -> Self {
        Self {
            plugins: BTreeMap::new(),
            themes: BTreeMap::new(),
            install_events: Vec::new(),
        }
    }

    pub fn add_plugin(&mut self, plugin: Plugin) -> Result<(), AetherNvimError> {
        if plugin.name.trim().is_empty() {
            return Err(AetherNvimError::EmptyPluginName);
        }
        if plugin.repository.trim().is_empty() {
            return Err(AetherNvimError::EmptyRepository);
        }
        let id = plugin.id.clone();
        if self.plugins.contains_key(&id) {
            return Err(AetherNvimError::DuplicatePlugin(id.clone()));
        }
        self.plugins.insert(id, plugin);
        Ok(())
    }

    pub fn remove_plugin(&mut self, id: &str) -> Result<(), AetherNvimError> {
        if !self.plugins.contains_key(id) {
            return Err(AetherNvimError::PluginNotFound(id.into()));
        }
        self.plugins.remove(id);
        Ok(())
    }

    pub fn get_plugin(&self, id: &str) -> Option<&Plugin> {
        self.plugins.get(id)
    }

    pub fn list_plugins(&self) -> impl Iterator<Item = &Plugin> {
        self.plugins.values()
    }

    pub fn plugin_count(&self) -> usize {
        self.plugins.len()
    }

    pub fn add_theme(&mut self, theme: Theme) -> Result<(), AetherNvimError> {
        if theme.name.trim().is_empty() {
            return Err(AetherNvimError::EmptyThemeName);
        }
        let id = theme.id.clone();
        if self.themes.contains_key(&id) {
            return Err(AetherNvimError::DuplicateTheme(id.clone()));
        }
        self.themes.insert(id, theme);
        Ok(())
    }

    pub fn remove_theme(&mut self, id: &str) -> Result<(), AetherNvimError> {
        if !self.themes.contains_key(id) {
            return Err(AetherNvimError::ThemeNotFound(id.into()));
        }
        self.themes.remove(id);
        Ok(())
    }

    pub fn get_theme(&self, id: &str) -> Option<&Theme> {
        self.themes.get(id)
    }

    pub fn list_themes(&self) -> impl Iterator<Item = &Theme> {
        self.themes.values()
    }

    pub fn theme_count(&self) -> usize {
        self.themes.len()
    }

    pub fn add_install_event(&mut self, event: InstallEvent) {
        self.install_events.push(event);
    }

    pub fn list_install_events(&self) -> &[InstallEvent] {
        &self.install_events
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_AETHER_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/aether.nvim.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            plugins: BTreeMap<String, Plugin>,
            themes: BTreeMap<String, Theme>,
            install_events: Vec<InstallEvent>,
        }
        let d = Disk {
            plugins: self.plugins.clone(),
            themes: self.themes.clone(),
            install_events: self.install_events.clone(),
        };
        let j = serde_json::to_string_pretty(&d).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // aether.nvim state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct Disk {
            plugins: BTreeMap<String, Plugin>,
            themes: BTreeMap<String, Theme>,
            install_events: Vec<InstallEvent>,
        }
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let d: Disk = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self {
            plugins: d.plugins,
            themes: d.themes,
            install_events: d.install_events,
        })
    }
}

impl Default for AetherNvim {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let m = AetherNvim::new();
        assert_eq!(m.plugin_count(), 0);
        assert_eq!(m.theme_count(), 0);
    }

    #[test]
    fn test_add_plugin() {
        let mut m = AetherNvim::new();
        let plugin = Plugin {
            id: "p1".into(),
            name: "nvim-treesitter".into(),
            repository: "nvim-treesitter/nvim-treesitter".into(),
            branch: "main".into(),
            source: PluginSource::GitHub,
            load_type: LoadType::Start,
            enabled: true,
            config: String::new(),
        };
        m.add_plugin(plugin).unwrap();
        assert_eq!(m.plugin_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected() {
        let mut m = AetherNvim::new();
        let plugin = Plugin {
            id: "p1".into(),
            name: "".into(),
            repository: "nvim-treesitter/nvim-treesitter".into(),
            branch: "main".into(),
            source: PluginSource::GitHub,
            load_type: LoadType::Start,
            enabled: true,
            config: String::new(),
        };
        assert!(m.add_plugin(plugin).is_err());
    }

    #[test]
    fn test_add_theme() {
        let mut m = AetherNvim::new();
        let theme = Theme {
            id: "t1".into(),
            name: "Tokyo Night".into(),
            background: "#1a1b26".into(),
            foreground: "#a9b1d6".into(),
            enabled: true,
        };
        m.add_theme(theme).unwrap();
        assert_eq!(m.theme_count(), 1);
    }

    #[test]
    fn test_install_events() {
        let mut m = AetherNvim::new();
        let event = InstallEvent {
            id: "e1".into(),
            plugin_id: "p1".into(),
            action: "installed".into(),
            timestamp: 1,
        };
        m.add_install_event(event);
        assert_eq!(m.list_install_events().len(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut m = AetherNvim::new();
        let plugin = Plugin {
            id: "p1".into(),
            name: "nvim-treesitter".into(),
            repository: "nvim-treesitter/nvim-treesitter".into(),
            branch: "main".into(),
            source: PluginSource::GitHub,
            load_type: LoadType::Start,
            enabled: true,
            config: String::new(),
        };
        m.add_plugin(plugin).unwrap();
        let path = PathBuf::from("/tmp/test-aether.json");
        m.save_to(&path).unwrap();
        let m2 = AetherNvim::load_from(&path).unwrap();
        assert_eq!(m2.plugin_count(), 1);
        std::fs::remove_file(path).ok();
    }
}
