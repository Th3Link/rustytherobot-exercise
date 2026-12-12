use serde::Deserialize;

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
