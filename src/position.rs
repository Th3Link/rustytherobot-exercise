use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    // chebyshev
    pub fn distance(&self, other_position: &Position) -> u32 {
        self.x
            .abs_diff(other_position.x)
            .max(self.y.abs_diff(other_position.y))
    }
}
