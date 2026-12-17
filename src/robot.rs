use crate::{direction::Direction, position::Position};
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use thiserror::Error;

const MAX_UP_STPES: i32 = 3;
const MAX_BATTERY_LEVEL: i32 = 200;

#[derive(Debug, PartialEq, Error)]
pub enum MovementError {
    #[error("Robot cannot move that far")]
    TooFar,
    #[error("Robot tired... Battery empty")]
    BatteryEmpty,
}

pub trait Movable {
    fn move_robot(&mut self, direction: &Direction) -> Result<(), MovementError>;
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Robot {
    name: String,
    position: Position,
    battery_level: i32,
}

impl Movable for Robot {
    fn move_robot(&mut self, direction: &Direction) -> Result<(), MovementError> {
        if self.battery_level <= 0 {
            return Err(MovementError::BatteryEmpty);
        }

        match direction {
            Direction::Up { steps } => {
                if *steps > MAX_UP_STPES {
                    return Err(MovementError::TooFar);
                }
                self.position.y += steps;
                self.battery_level -= steps;
            }
            Direction::Down => {
                self.position.y -= 1;
                self.battery_level -= 1;
            }
            Direction::Left => {
                self.position.x -= 1;
                self.battery_level -= 1;
            }
            Direction::Right => {
                self.position.x += 1;
                self.battery_level -= 1;
            }
        }
        Ok(())
    }
}

impl Display for Robot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Hi  my name is {}, I am on ({}/{}). My battery level is at {} on aarch64",
            self.name, self.position.x, self.position.y, self.battery_level
        )
    }
}

impl Robot {
    pub fn new(name: &str, position: &Position) -> Self {
        Self {
            name: String::from(name),
            position: *position,
            battery_level: MAX_BATTERY_LEVEL,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn rename(&mut self, new_name: &str) {
        tracing::info!(robot = self.name, new_name = new_name, "renamed robot");
        self.name = String::from(new_name);
    }

    pub fn charge(&mut self) {
        self.battery_level = MAX_BATTERY_LEVEL;
    }

    pub fn path(&self, direction: &Direction) -> Vec<Position> {
        match direction {
            Direction::Up { steps } => (1..=*steps)
                .map(|step| Position {
                    x: self.position.x,
                    y: self.position.y + step,
                })
                .collect(),
            Direction::Down => vec![Position {
                x: self.position.x,
                y: self.position.y - 1,
            }],
            Direction::Left => vec![Position {
                x: self.position.x - 1,
                y: self.position.y,
            }],
            Direction::Right => vec![Position {
                x: self.position.x + 1,
                y: self.position.y,
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_robot() {
        let mut robot = Robot::new(&String::from("Rusty"), &Position::default());
        let result = robot.move_robot(&Direction::Up {
            steps: MAX_UP_STPES,
        });
        assert!(result.is_ok());
        assert_eq!(robot.position.x, 0);
        assert_eq!(robot.position.y, 3);
    }

    #[test]
    fn move_robot_toofar() {
        let mut robot = Robot::new("Rusty", &Position::default());
        let result = robot.move_robot(&Direction::Up {
            steps: MAX_UP_STPES + 1,
        });
        assert_eq!(result, Err(MovementError::TooFar));
        assert_eq!(robot.position.x, 0);
        assert_eq!(robot.position.y, 0);
    }
}
