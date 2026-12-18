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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case((0,0), (0,0), 0)]
    #[case((0,0), (1,0), 1)]
    #[case((0,0), (0,1), 1)]
    #[case((0,0), (1,1), 1)]
    #[case((0,0), (3,5), 5)]
    #[case((-2,-3), (2,3), 6)]
    fn distance_a_b(#[case] a: (i32, i32), #[case] b: (i32, i32), #[case] expectaion: u32) {
        let position_a = Position { x: a.0, y: a.1 };
        let position_b = Position { x: b.0, y: b.1 };
        assert_eq!(position_a.distance(&position_b), expectaion);
        assert_eq!(position_b.distance(&position_a), expectaion);
    }
}
