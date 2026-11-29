// Configuration for KuroMini (TOML).

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowConfig {
    pub x: i16,
    pub y: i16,
    pub opacity: u32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            x: 100,
            y: 100,
            opacity: 0x8000_0000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Config {
    pub window: WindowConfig,
    pub skin: Option<String>,
    pub global_input: bool,
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)?;
        let cfg: Config = toml::from_str(&text)?;
        Ok(cfg)
    }
}

pub fn resolve_config_path(args: &[String]) -> Option<PathBuf> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--config" {
            if let Some(p) = args.get(i + 1) {
                return Some(PathBuf::from(p));
            }
        }
        i += 1;
    }
    for cand in ["./kuro-mini.toml", "./config.toml"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home).join(".config/kuro-mini/config.toml");
        if p.exists() {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_config() {
        let text = r#"
skin = "skins/default.toml"
global_input = true

[window]
x = 10
y = 20
opacity = 2147483648
"#;
        let cfg: Config = toml::from_str(text).unwrap();
        assert_eq!(cfg.window.x, 10);
        assert_eq!(cfg.window.y, 20);
        assert!(cfg.global_input);
        assert_eq!(cfg.skin.as_deref(), Some("skins/default.toml"));
    }

    #[test]
    fn default_config() {
        let cfg = Config::default();
        assert_eq!(cfg.window.x, 100);
        assert!(!cfg.global_input);
    }
}
