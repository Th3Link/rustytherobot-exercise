use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

const DEFAULT_WALL_RATIO: f64 = 0.16;
const DEFAULT_CHARGEPAD_RATIO: f64 = 0.08;

#[derive(Debug, Error)]
pub enum ConfigLoadError {
    #[error("could not work out project dirs")]
    ProjectDirs,
    #[error("cound not create directory")]
    Io(#[from] std::io::Error),
    #[error("toml invalid")]
    Toml(#[from] toml::de::Error),
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(default)]
pub struct Config {
    pub world_size_x: i32,
    pub world_size_y: i32,
    pub wall_ratio: f64,
    pub chargepad_ratio: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            world_size_x: 13,
            world_size_y: 13,
            wall_ratio: DEFAULT_WALL_RATIO,
            chargepad_ratio: DEFAULT_CHARGEPAD_RATIO,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self, ConfigLoadError> {
        let project_dirs = directories::ProjectDirs::from("dev", "luehr", "rustytherobot")
            .ok_or(ConfigLoadError::ProjectDirs)?;
        let config_dir = project_dirs.config_dir();

        std::fs::create_dir_all(config_dir)?;

        let config_path = config_dir.join("config.toml");
        Self::load_from(config_path)
    }
    fn load_from(path: impl AsRef<Path>) -> Result<Self, ConfigLoadError> {
        let config_data = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&config_data)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_valid_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        std::fs::write(
            &path,
            r#"
            world_size_x = 30
            world_size_y = 40
            "#,
        )
        .unwrap();

        let config = Config::load_from(path).unwrap();

        assert_eq!(config.world_size_x, 30);
        assert_eq!(config.world_size_y, 40);
        assert_eq!(config.wall_ratio, DEFAULT_WALL_RATIO);
        assert_eq!(config.chargepad_ratio, DEFAULT_CHARGEPAD_RATIO);
    }

    #[test]
    fn load_missing_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        assert!(matches!(
            Config::load_from(path),
            Err(ConfigLoadError::Io(_))
        ));
    }

    #[test]
    fn load_invalid_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");

        std::fs::write(
            &path,
            r#"
            invalid = [
            "#,
        )
        .unwrap();

        assert!(matches!(
            Config::load_from(path),
            Err(ConfigLoadError::Toml(_))
        ));
    }
}
