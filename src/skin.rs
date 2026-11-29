// Skin system for KuroMini.
//
// A skin is a TOML file describing the cat's colours and a few geometry
// knobs. The file is loaded at startup and polled for changes so edits are
// picked up at runtime (hot-reload) without restarting the app.
//
// Format example:
//
//   [meta]
//   name = "Midnight"
//   version = 1
//
//   [colors]
//   body        = [0.18, 0.18, 0.22, 1.0]
//   ear_inner   = [0.55, 0.45, 0.40, 1.0]
//   eye         = [0.95, 0.85, 0.20, 1.0]
//   whisker     = [0.85, 0.85, 0.90, 0.35]
//   nose        = [0.85, 0.30, 0.30, 1.0]
//   pupil       = [0.05, 0.05, 0.10, 1.0]
//
//   [geometry]
//   body_radius = 34.0
//   head_radius = 24.0
//   eye_radius  = 4.0
//   pupil_radius = 1.6
//   nose_radius = 2.6

use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(default)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Default for Rgba {
    fn default() -> Self {
        Self {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        }
    }
}

impl From<[f64; 4]> for Rgba {
    fn from(v: [f64; 4]) -> Self {
        Self {
            r: v[0],
            g: v[1],
            b: v[2],
            a: v[3],
        }
    }
}

// Serde helper: accept either an array or a table.
mod color_serde {
    use super::Rgba;
    use serde::{Deserialize, Deserializer};

    pub fn deserialize<'de, D>(de: D) -> Result<Rgba, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Arr([f64; 4]),
            Tbl { r: f64, g: f64, b: f64, a: f64 },
        }
        match Repr::deserialize(de)? {
            Repr::Arr(a) => Ok(Rgba::from(a)),
            Repr::Tbl { r, g, b, a } => Ok(Rgba { r, g, b, a }),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Meta {
    pub name: String,
    pub version: i32,
}

impl Default for Meta {
    fn default() -> Self {
        Self {
            name: "KuroMini Default".into(),
            version: 1,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Colors {
    #[serde(
        deserialize_with = "color_serde::deserialize",
        default = "Colors::default_body"
    )]
    pub body: Rgba,
    #[serde(
        deserialize_with = "color_serde::deserialize",
        default = "Colors::default_ear_inner"
    )]
    pub ear_inner: Rgba,
    #[serde(
        deserialize_with = "color_serde::deserialize",
        default = "Colors::default_eye"
    )]
    pub eye: Rgba,
    #[serde(
        deserialize_with = "color_serde::deserialize",
        default = "Colors::default_whisker"
    )]
    pub whisker: Rgba,
    #[serde(
        deserialize_with = "color_serde::deserialize",
        default = "Colors::default_nose"
    )]
    pub nose: Rgba,
    #[serde(
        deserialize_with = "color_serde::deserialize",
        default = "Colors::default_pupil"
    )]
    pub pupil: Rgba,
}

impl Colors {
    fn default_body() -> Rgba {
        [0.18, 0.18, 0.22, 1.0].into()
    }
    fn default_ear_inner() -> Rgba {
        [0.55, 0.45, 0.40, 1.0].into()
    }
    fn default_eye() -> Rgba {
        [0.95, 0.85, 0.20, 1.0].into()
    }
    fn default_whisker() -> Rgba {
        [0.85, 0.85, 0.90, 0.35].into()
    }
    fn default_nose() -> Rgba {
        [0.85, 0.30, 0.30, 1.0].into()
    }
    fn default_pupil() -> Rgba {
        [0.05, 0.05, 0.10, 1.0].into()
    }
}

impl Default for Colors {
    fn default() -> Self {
        Self {
            body: Colors::default_body(),
            ear_inner: Colors::default_ear_inner(),
            eye: Colors::default_eye(),
            whisker: Colors::default_whisker(),
            nose: Colors::default_nose(),
            pupil: Colors::default_pupil(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Geometry {
    pub body_radius: f64,
    pub head_radius: f64,
    pub eye_radius: f64,
    pub pupil_radius: f64,
    pub nose_radius: f64,
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            body_radius: 34.0,
            head_radius: 24.0,
            eye_radius: 4.0,
            pupil_radius: 1.6,
            nose_radius: 2.6,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(default)]
pub struct Skin {
    pub meta: Meta,
    pub colors: Colors,
    pub geometry: Geometry,
}

impl Skin {
    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let text = fs::read_to_string(path)?;
        let skin: Skin = toml::from_str(&text)?;
        Ok(skin)
    }
}

fn mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}

pub struct SkinManager {
    path: Option<PathBuf>,
    skin: Skin,
    last_modified: Option<SystemTime>,
}

impl SkinManager {
    pub fn new(path: Option<PathBuf>) -> Self {
        let (skin, last_modified) = match &path {
            Some(p) => (Skin::load(p).unwrap_or_default(), mtime(p)),
            None => (Skin::default(), None),
        };
        Self {
            path,
            skin,
            last_modified,
        }
    }

    pub fn skin(&self) -> &Skin {
        &self.skin
    }

    /// Poll the skin file for changes and hot-reload if modified.
    pub fn poll(&mut self) {
        let Some(path) = &self.path else { return };
        let mt = mtime(path);
        if mt != self.last_modified {
            if let Ok(s) = Skin::load(path) {
                self.skin = s;
            }
            self.last_modified = mt;
        }
    }
}

/// Resolve a skin path from CLI args or default search locations.
pub fn resolve_skin_path(args: &[String]) -> Option<PathBuf> {
    // --skin <path>
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--skin" {
            if let Some(p) = args.get(i + 1) {
                return Some(PathBuf::from(p));
            }
        }
        i += 1;
    }
    // default search
    for cand in ["./kuro-mini.toml", "./skin.toml"] {
        let p = PathBuf::from(cand);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home).join(".config/kuro-mini/skin.toml");
        if p.exists() {
            return Some(p);
        }
    }
    None
}
