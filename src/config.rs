use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigLoadError {
    #[error("could not work out project dirs")]
    ProjectDirs,
    #[error("cound not create directory")]
    Io(#[from] std::io::Error),
    #[error("toml invalid")]
    Toml(#[from] toml::de::Error),
}

#[derive(Deserialize)]
#[serde(default)]
pub struct Config {
    pub world_size_x: i32,
    pub world_size_y: i32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            world_size_x: 13,
            world_size_y: 13,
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
        let config_data = std::fs::read_to_string(&config_path)?;
        Ok(toml::from_str(&config_data)?)
    }
}
