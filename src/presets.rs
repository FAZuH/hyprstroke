use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::config::{Anchor, Config, Motion, OpacityMode};

pub struct Preset {
    pub name: &'static str,
    pub description: &'static str,
    pub config: Config,
}

pub fn builtin() -> &'static [Preset] {
    static PRESETS: OnceLock<Vec<Preset>> = OnceLock::new();
    PRESETS.get_or_init(|| {
        let mut balanced = Config::default();
        balanced.max_keys = 6;
        balanced.show_modifiers = true;
        balanced.color_modifiers = true;
        balanced.combine_chords = true;
        balanced.combine_require_modifier = true;
        balanced.deduplicate_repeated_bubbles = true;
        balanced.separate_by_space = true;
        balanced.key_lifetime_ms = 1200;

        let mut minimal = Config::default();
        minimal.max_keys = 4;
        minimal.show_modifiers = false;
        minimal.combine_chords = true;
        minimal.deduplicate_repeated_bubbles = true;
        minimal.separate_by_max_keys = false;
        minimal.separate_by_space = false;
        minimal.separate_by_time = false;
        minimal.separate_by_enter = false;
        minimal.key_lifetime_ms = 800;
        minimal.gap = 4.0;

        let mut presentation = Config::default();
        presentation.opacity_mode = OpacityMode::Static;
        presentation.color_modifiers = true;
        presentation.font_size = 28.0;
        presentation.radius = 12.0;
        presentation.key_lifetime_ms = 2000;
        presentation.descriptive_key_names = true;
        presentation.max_keys = 6;
        presentation.anchor = Anchor::BottomCenter;

        let mut trail = Config::default();
        trail.motion = Motion::FreeFloat;
        trail.opacity_mode = OpacityMode::ByTime;
        trail.opacity_fade_ms = Some(2000);
        trail.max_keys = 10;
        trail.key_lifetime_ms = 3000;
        trail.font_size = 18.0;

        vec![
            Preset {
                name: "Balanced",
                description: "Moderate history with chord merging and deduplication.",
                config: balanced,
            },
            Preset {
                name: "Minimal",
                description: "Four bare bubbles, no modifiers and no separation.",
                config: minimal,
            },
            Preset {
                name: "Presentation",
                description: "Large descriptive bubbles for screen sharing.",
                config: presentation,
            },
            Preset {
                name: "Trail",
                description: "Long-lived drifting bubbles that fade with age.",
                config: trail,
            },
        ]
    })
}

#[derive(Debug, thiserror::Error)]
pub enum PresetError {
    #[error("preset name must use letters, digits, dash or underscore")]
    InvalidName,
    #[error("preset not found: {0}")]
    NotFound(String),
    #[error("cannot read preset: {0}")]
    Read(#[from] std::io::Error),
    #[error("cannot parse preset: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("cannot serialise preset: {0}")]
    Serialize(#[from] toml::ser::Error),
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

pub fn presets_dir() -> PathBuf {
    Config::path()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("presets")
}

pub fn user_preset_names() -> Vec<String> {
    user_preset_names_in(&presets_dir())
}

fn user_preset_names_in(dir: &Path) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("toml") {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                if valid_name(stem) {
                    names.push(stem.to_owned());
                }
            }
        }
    }
    names.sort();
    names
}

fn preset_file(dir: &Path, name: &str) -> Result<PathBuf, PresetError> {
    if !valid_name(name) {
        return Err(PresetError::InvalidName);
    }
    Ok(dir.join(format!("{name}.toml")))
}

pub fn save_user_preset(name: &str, config: &Config) -> Result<(), PresetError> {
    save_user_preset_in(&presets_dir(), name, config)
}

pub fn save_user_preset_in(dir: &Path, name: &str, config: &Config) -> Result<(), PresetError> {
    let path = preset_file(dir, name)?;
    std::fs::create_dir_all(dir)?;
    let text = toml::to_string_pretty(config)?;
    std::fs::write(path, text)?;
    Ok(())
}

pub fn load_user_preset(name: &str) -> Result<Config, PresetError> {
    load_user_preset_in(&presets_dir(), name)
}

pub fn delete_user_preset(name: &str) -> Result<(), PresetError> {
    delete_user_preset_in(&presets_dir(), name)
}

pub fn delete_user_preset_in(dir: &Path, name: &str) -> Result<(), PresetError> {
    let path = preset_file(dir, name)?;
    std::fs::remove_file(&path).map_err(|source| match source.kind() {
        std::io::ErrorKind::NotFound => PresetError::NotFound(name.to_owned()),
        _ => PresetError::Read(source),
    })
}

pub fn load_user_preset_in(dir: &Path, name: &str) -> Result<Config, PresetError> {
    let path = preset_file(dir, name)?;
    let text = std::fs::read_to_string(path).map_err(|source| match source.kind() {
        std::io::ErrorKind::NotFound => PresetError::NotFound(name.to_owned()),
        _ => PresetError::Read(source),
    })?;
    Ok(toml::from_str(&text)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_presets_are_four_and_none_is_the_current_default() {
        let presets = builtin();
        assert_eq!(presets.len(), 4);
        let default = Config::default();
        for preset in presets {
            assert_ne!(
                preset.config.max_keys, default.max_keys,
                "{} looks like the default",
                preset.name
            );
        }
    }

    #[test]
    fn user_preset_round_trips_and_rejects_unsafe_names() {
        let dir = std::env::temp_dir().join(format!(
            "hyprstroke-preset-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut cfg = Config::default();
        cfg.max_keys = 11;
        cfg.gap = 9.0;
        save_user_preset_in(&dir, "my-preset", &cfg).unwrap();
        assert_eq!(user_preset_names_in(&dir), vec!["my-preset".to_owned()]);
        let loaded = load_user_preset_in(&dir, "my-preset").unwrap();
        assert_eq!(loaded.max_keys, 11);
        assert_eq!(loaded.gap, 9.0);
        assert!(save_user_preset_in(&dir, "../escape", &cfg).is_err());
        assert!(save_user_preset_in(&dir, "", &cfg).is_err());
        assert!(load_user_preset_in(&dir, "a/b").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn delete_removes_a_user_preset_and_reports_what_is_missing() {
        let dir = std::env::temp_dir().join(format!(
            "hyprstroke-preset-delete-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let cfg = Config::default();
        save_user_preset_in(&dir, "gone", &cfg).unwrap();
        assert_eq!(user_preset_names_in(&dir), vec!["gone".to_owned()]);

        delete_user_preset_in(&dir, "gone").unwrap();
        assert!(user_preset_names_in(&dir).is_empty());
        assert!(matches!(
            load_user_preset_in(&dir, "gone"),
            Err(PresetError::NotFound(ref name)) if name == "gone"
        ));
        assert!(matches!(
            delete_user_preset_in(&dir, "gone"),
            Err(PresetError::NotFound(ref name)) if name == "gone"
        ));
        assert!(matches!(
            delete_user_preset_in(&dir, "bad/name"),
            Err(PresetError::InvalidName)
        ));

        let builtins_before = builtin().len();
        let _ = delete_user_preset_in(&dir, "Balanced");
        assert_eq!(builtin().len(), builtins_before, "built-ins are static");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
