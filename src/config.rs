use serde::Deserialize;

#[derive(Deserialize)]
#[serde(default)]
pub struct Config {
    world_size_x: i32,
    world_size_y: i32,
    wall_ratio: f64,
    chargepad_ratio: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            world_size_x: 100,
            world_size_y: 100,
            wall_ratio: 0.1,
            chargepad_ratio: 0.1,
        }
    }
}
