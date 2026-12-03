use std::fmt::Display;

#[derive(Debug)]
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
        other_robot: &Robot,
    ) -> Result<(), MovementError>;
}

pub struct Robot {
    id: i32,
    position: (i32, i32),
    battery_level: i32,
}

impl Movable for Robot {
    fn move_robot(
        &mut self,
        direction: Direction,
        other_robot: &Robot,
    ) -> Result<(), MovementError> {
        self.would_collide(&direction, other_robot)?;
        match direction {
            Direction::Up(step) => {
                if step > 3 {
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
            "Hi my id is {}, I am on ({}/{}). My battery level is at {}",
            self.id, self.position.0, self.position.1, self.battery_level
        )
    }
}

impl Robot {
    pub fn new(id: i32) -> Self {
        Self {
            id,
            position: (0, 0),
            battery_level: 200,
        }
    }

    pub fn charge(&mut self) {
        self.battery_level = 200;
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
