use std::fmt::Display;

const MAX_UP_STPES: i32 = 3;
const MAX_BATTERY_LEVEL: i32 = 200;

#[derive(Debug, PartialEq)]
pub enum MovementError {
    TooFar,
    WouldCollide,
}

#[derive(PartialEq)]
pub enum Direction {
    Up(i32),
    Down,
    Left,
    Right,
}

pub trait Movable {
    fn move_robot(
        &mut self,
        direction: Direction,
        other_robot: Option<&Robot>,
    ) -> Result<(), MovementError>;
}

#[derive(Debug)]
pub struct Robot {
    id: i32,
    name: String,
    position: (i32, i32),
    battery_level: i32,
}

impl Movable for Robot {
    fn move_robot(
        &mut self,
        direction: Direction,
        other_robot: Option<&Robot>,
    ) -> Result<(), MovementError> {
        if let Some(other_robot) = other_robot {
            self.would_collide(&direction, other_robot)?;
        }
        match direction {
            Direction::Up(step) => {
                if step > MAX_UP_STPES {
                    return Err(MovementError::TooFar);
                }
                self.position.1 += step;
                self.battery_level -= step;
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
            "Hi my id is {} and my name is {}, I am on ({}/{}). My battery level is at {} on aarch64",
            self.id, self.name, self.position.0, self.position.1, self.battery_level
        )
    }
}

impl Robot {
    pub fn new(id: i32, name: &str) -> Self {
        Self {
            id,
            name: String::from(name),
            position: (0, 0),
            battery_level: MAX_BATTERY_LEVEL,
        }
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
            Direction::Up(step) => {
                position.1 += step;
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
        let mut robot = Robot::new(16, &String::from("Rusty"));
        let result = robot.move_robot(Direction::Up(MAX_UP_STPES), None);
        assert!(result.is_ok());
        assert_eq!(robot.position.0, 0);
        assert_eq!(robot.position.1, 3);
    }

    #[test]
    fn move_robot_toofar() {
        let mut robot = Robot::new(16, "Rusty");
        let result = robot.move_robot(Direction::Up(MAX_UP_STPES + 1), None);
        assert_eq!(result, Err(MovementError::TooFar));
        assert_eq!(robot.position.0, 0);
        assert_eq!(robot.position.1, 0);
    }
}
