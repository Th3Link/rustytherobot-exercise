use crate::direction::Direction;
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use thiserror::Error;

const MAX_UP_STPES: i32 = 3;
const MAX_BATTERY_LEVEL: i32 = 200;

#[derive(Debug, Error)]
pub enum RobotLoadError {
    #[error("could not work out project dirs")]
    ProjectDirs,
    #[error("cound not create directory")]
    Io(#[from] std::io::Error),
    #[error("json invalid")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, PartialEq)]
pub enum MovementError {
    TooFar,
    WouldCollide,
}

pub trait Movable {
    fn move_robot(
        &mut self,
        direction: &Direction,
        other_robot: Option<&Robot>,
    ) -> Result<(), MovementError>;
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Robot {
    name: String,
    position: (i32, i32),
    battery_level: i32,
}

impl Movable for Robot {
    fn move_robot(
        &mut self,
        direction: &Direction,
        other_robot: Option<&Robot>,
    ) -> Result<(), MovementError> {
        if let Some(other_robot) = other_robot {
            self.would_collide(direction, other_robot)?;
        }
        match *direction {
            Direction::Up { steps } => {
                if steps > MAX_UP_STPES {
                    return Err(MovementError::TooFar);
                }
                self.position.1 += steps;
                self.battery_level -= steps;
            }
            Direction::Down => {
                self.position.1 -= 1;
                self.battery_level -= 1;
            }
            Direction::Left => {
                self.position.0 -= 1;
                self.battery_level -= 1;
            }
            Direction::Right => {
                self.position.0 += 1;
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
            self.name, self.position.0, self.position.1, self.battery_level
        )
    }
}

impl Robot {
    pub fn new(name: &str) -> Self {
        Self {
            name: String::from(name),
            position: (0, 0),
            battery_level: MAX_BATTERY_LEVEL,
        }
    }

    pub fn load() -> Result<Self, RobotLoadError> {
        let project_dirs = directories::ProjectDirs::from("dev", "luehr", "rustytherobot")
            .ok_or(RobotLoadError::ProjectDirs)?;
        let data_dir = project_dirs.data_dir();

        std::fs::create_dir_all(data_dir)?;

        let path = data_dir.join("rustytherobot.json");
        let data = std::fs::read_to_string(&path)?;
        Ok(serde_json::from_str(&data)?)
    }

    pub fn store(&self) -> anyhow::Result<()> {
        let project_dirs = directories::ProjectDirs::from("dev", "luehr", "rustytherobot")
            .ok_or(RobotLoadError::ProjectDirs)?;
        let data_dir = project_dirs.data_dir();

        std::fs::create_dir_all(data_dir)?;

        let path = data_dir.join("rustytherobot.json");
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(path, data)?;
        Ok(())
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn position(&self) -> (i32, i32) {
        self.position
    }

    pub fn rename(&mut self, new_name: &str) {
        tracing::info!(robot = self.name, new_name = new_name, "renamed robot");
        self.name = String::from(new_name);
    }

    pub fn charge(&mut self) {
        self.battery_level = MAX_BATTERY_LEVEL;
    }

    fn would_collide(
        &self,
        direction: &Direction,
        other_robot: &Robot,
    ) -> Result<(), MovementError> {
        let mut position = self.position;

        match direction {
            Direction::Up { steps } => {
                position.1 += steps;
            }
            Direction::Down => {
                position.1 -= 1;
            }
            Direction::Left => {
                position.0 -= 1;
            }
            Direction::Right => {
                position.0 += 1;
            }
        }

        if position == other_robot.position {
            Err(MovementError::WouldCollide)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_robot() {
        let mut robot = Robot::new(&String::from("Rusty"));
        let result = robot.move_robot(
            &Direction::Up {
                steps: MAX_UP_STPES,
            },
            None,
        );
        assert!(result.is_ok());
        assert_eq!(robot.position.0, 0);
        assert_eq!(robot.position.1, 3);
    }

    #[test]
    fn move_robot_toofar() {
        let mut robot = Robot::new("Rusty");
        let result = robot.move_robot(
            &Direction::Up {
                steps: MAX_UP_STPES + 1,
            },
            None,
        );
        assert_eq!(result, Err(MovementError::TooFar));
        assert_eq!(robot.position.0, 0);
        assert_eq!(robot.position.1, 0);
    }
}
