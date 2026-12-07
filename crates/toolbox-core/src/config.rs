use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Result, ToolError};

pub const DEFAULT_STUDENT_PATH: &str =
    r"C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    #[serde(
        default,
        rename = "first_launch_time",
        skip_serializing_if = "Option::is_none"
    )]
    pub first_launch_time: Option<String>,
    #[serde(default, rename = "fontPath", skip_serializing_if = "Option::is_none")]
    pub font_path: Option<PathBuf>,
    #[serde(default, rename = "bgPath", skip_serializing_if = "Option::is_none")]
    pub bg_path: Option<PathBuf>,
    #[serde(default = "default_theme_light", rename = "themeLight")]
    pub theme_light: bool,
    #[serde(default = "default_bg_opacity", rename = "bgOpacity")]
    pub bg_opacity: f32,
    #[serde(default, rename = "studentPath")]
    pub student_path: PathBuf,
    #[serde(default, rename = "studentExeName")]
    pub student_exe_name: String,
    #[serde(default, rename = "studentPath_have_been_modified")]
    pub student_path_modified: bool,
    #[serde(
        default,
        rename = "studentClientVer",
        skip_serializing_if = "Option::is_none"
    )]
    pub student_client_ver: Option<u16>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            first_launch_time: None,
            font_path: None,
            bg_path: None,
            theme_light: default_theme_light(),
            bg_opacity: default_bg_opacity(),
            student_path: PathBuf::from(DEFAULT_STUDENT_PATH),
            student_exe_name: "Student.exe".into(),
            student_path_modified: false,
            student_client_ver: None,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(path)?;
        Self::from_legacy_json(&raw)
    }

    pub fn from_legacy_json(raw: &str) -> Result<Self> {
        let value: Value = serde_json::from_str(raw)?;
        let map = match value {
            Value::Object(m) => m,
            _ => return Err(ToolError::InvalidCommand("配置文件顶层不是对象".into())),
        };
        Ok(Self {
            first_launch_time: pick_string(&map, &["first_launch_time"]),
            font_path: pick_string(&map, &["fontPath", "fort"]).map(PathBuf::from),
            bg_path: pick_string(&map, &["bgPath", "bg"]).map(PathBuf::from),
            theme_light: pick_bool(&map, "themeLight").unwrap_or_else(default_theme_light),
            bg_opacity: pick_f32(&map, "bgOpacity").unwrap_or_else(default_bg_opacity),
            student_path: pick_string(&map, &["studentPath"])
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(DEFAULT_STUDENT_PATH)),
            student_exe_name: pick_string(&map, &["studentExeName"])
                .unwrap_or_else(|| "Student.exe".into()),
            student_path_modified: pick_bool(&map, "studentPath_have_been_modified")
                .unwrap_or(false),
            student_client_ver: pick_u16(&map, "studentClientVer"),
        })
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let text = serde_json::to_string_pretty(self)?;
        // Write next to the target and rename, so a crash mid-write cannot
        // leave a truncated config behind.
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, text)?;
        std::fs::rename(&temp, path)?;
        Ok(())
    }
}

pub fn default_config_path() -> &'static Path {
    Path::new(r"C:\ToolBoxConfig.json")
}

fn as_string(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn pick_string(map: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(value) = map.get(*key) {
            if value.is_null() {
                return None;
            }
            if let Some(s) = as_string(value) {
                return Some(s);
            }
        }
    }
    None
}

fn pick_bool(map: &Map<String, Value>, key: &str) -> Option<bool> {
    match map.get(key) {
        Some(Value::Bool(b)) => Some(*b),
        // The old Python tool wrote some flags as 0/1 integers.
        Some(Value::Number(n)) => n.as_i64().map(|v| v != 0),
        Some(Value::String(s)) => s.parse().ok(),
        _ => None,
    }
}

fn default_theme_light() -> bool {
    true
}

fn default_bg_opacity() -> f32 {
    0.6
}

fn pick_f32(map: &Map<String, Value>, key: &str) -> Option<f32> {
    match map.get(key) {
        Some(Value::Number(n)) => n.as_f64().map(|v| v as f32),
        Some(Value::String(s)) => s.parse().ok(),
        _ => None,
    }
}

fn pick_u16(map: &Map<String, Value>, key: &str) -> Option<u16> {
    match map.get(key) {
        Some(Value::Number(n)) => n.as_u64().and_then(|v| u16::try_from(v).ok()),
        Some(Value::String(s)) => s.parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use crate::config::Config;

    #[test]
    fn legacy_json_migrates_canonical_keys_and_types() {
        let fixture =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/legacy_config.json");
        let raw = match std::fs::read_to_string(&fixture) {
            Ok(v) => v,
            Err(e) => panic!("fixture read failed: {e}"),
        };
        let cfg = match Config::from_legacy_json(&raw) {
            Ok(v) => v,
            Err(e) => panic!("migration failed: {e}"),
        };

        assert_eq!(cfg.first_launch_time.as_deref(), Some("2024-01-01"));
        assert_eq!(cfg.font_path, Some(PathBuf::from(r"C:\new\font.ttf")));
        assert_eq!(cfg.bg_path, None);
        assert!(cfg.student_path_modified);
        assert_eq!(cfg.student_client_ver, Some(109));
        assert_eq!(cfg.student_exe_name, "MmcStudent.exe");
    }

    #[test]
    fn theme_and_opacity_are_migrated_and_saved() {
        let raw = r#"{"themeLight":false,"bgOpacity":0.25}"#;
        let cfg = match Config::from_legacy_json(raw) {
            Ok(v) => v,
            Err(e) => panic!("migration failed: {e}"),
        };
        assert!(!cfg.theme_light);
        assert!((cfg.bg_opacity - 0.25).abs() < 1e-6);

        let path = std::env::temp_dir().join("os-easy-toolbox-appearance-config.json");
        let _ = std::fs::remove_file(&path);
        match cfg.save(&path) {
            Ok(()) => {}
            Err(e) => panic!("save failed: {e}"),
        }
        let loaded = match Config::load(&path) {
            Ok(v) => v,
            Err(e) => panic!("load failed: {e}"),
        };
        let _ = std::fs::remove_file(&path);
        assert!(!loaded.theme_light);
        assert!((loaded.bg_opacity - 0.25).abs() < 1e-6);
    }

    #[test]
    fn missing_config_file_returns_defaults() {
        let path = std::env::temp_dir().join("os-easy-toolbox-nonexistent-config.json");
        let _ = std::fs::remove_file(&path);

        let cfg = match Config::load(&path) {
            Ok(v) => v,
            Err(e) => panic!("load failed: {e}"),
        };
        assert_eq!(cfg.student_exe_name, "Student.exe");
        assert_eq!(
            cfg.student_path,
            PathBuf::from(r"C:\Program Files (x86)\Os-Easy\os-easy multicast teaching system\")
        );
    }

    #[test]
    fn legacy_integer_booleans_are_accepted() {
        let raw = r#"{"themeLight":0,"studentPath_have_been_modified":1}"#;
        let cfg = match Config::from_legacy_json(raw) {
            Ok(v) => v,
            Err(e) => panic!("migration failed: {e}"),
        };
        assert!(!cfg.theme_light);
        assert!(cfg.student_path_modified);
    }

    #[test]
    fn save_leaves_no_temporary_file_behind() {
        let path = std::env::temp_dir().join("os-easy-toolbox-atomic-config.json");
        let _ = std::fs::remove_file(&path);
        match Config::default().save(&path) {
            Ok(()) => {}
            Err(e) => panic!("save failed: {e}"),
        }
        assert!(path.exists());
        assert!(!path.with_extension("json.tmp").exists());
        let _ = std::fs::remove_file(&path);
    }
}
