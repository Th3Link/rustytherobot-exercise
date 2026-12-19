use crate::{direction::Direction, position::Position};
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use thiserror::Error;

const MAX_UP_STPES: i32 = 3;
pub const MAX_BATTERY_LEVEL: u32 = 200;
const MAX_HEALTH: u32 = 100;
const REPAIR_ENERGY_COST: u32 = 30;

#[derive(Debug, Error)]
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
    battery_level: u32,
    health: u32,
}

impl Movable for Robot {
    fn move_robot(&mut self, direction: &Direction) -> Result<(), MovementError> {
        if self.battery_level == 0 {
            return Err(MovementError::BatteryEmpty);
        }

        match direction {
            Direction::Up { steps } => {
                if *steps > MAX_UP_STPES {
                    return Err(MovementError::TooFar);
                }
                self.position.y += steps;
                self.battery_level = self.battery_level.saturating_sub(*steps as u32);
            }
            Direction::Down => {
                self.position.y -= 1;
                self.battery_level = self.battery_level.saturating_sub(1);
            }
            Direction::Left => {
                self.position.x -= 1;
                self.battery_level = self.battery_level.saturating_sub(1);
            }
            Direction::Right => {
                self.position.x += 1;
                self.battery_level = self.battery_level.saturating_sub(1);
            }
        }
        Ok(())
    }
}

impl Display for Robot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Hi  my name is {}, I am on ({}/{}). My battery level is at {}. My health is at {}",
            self.name, self.position.x, self.position.y, self.battery_level, self.health
        )
    }
}

impl Robot {
    pub fn new(name: &str, position: &Position) -> Self {
        Self {
            name: String::from(name),
            position: *position,
            battery_level: MAX_BATTERY_LEVEL,
            health: MAX_HEALTH,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn position(&self) -> Position {
        self.position
    }

    pub fn battery_level(&self) -> u32 {
        self.battery_level
    }

    pub fn health(&self) -> u32 {
        self.health
    }

    pub fn rename(&mut self, new_name: &str) {
        tracing::info!(robot = self.name, new_name = new_name, "renamed robot");
        self.name = String::from(new_name);
    }

    pub fn charge(&mut self, energy: i32) -> i32 {
        let old = self.battery_level as i32;
        let new = old
            .saturating_add(energy)
            .clamp(0, MAX_BATTERY_LEVEL as i32);

        self.battery_level = new as u32;
        new - old
    }

    pub fn attack(&mut self, requested_power: u32) -> u32 {
        let requested_power = -(requested_power as i32);
        self.charge(requested_power).abs_diff(0)
    }

    pub fn take_damage(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage);
    }

    pub fn repair(&mut self) -> Result<(), MovementError> {
        const REPAIR_CHARGE: i32 = -(REPAIR_ENERGY_COST as i32);
        if self.charge(REPAIR_CHARGE) != REPAIR_CHARGE {
            return Err(MovementError::BatteryEmpty);
        }
        Ok(())
    }

    pub fn get_repaired(&mut self) {
        self.health = MAX_HEALTH;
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
        assert!(matches!(result, Err(MovementError::TooFar)));
        assert_eq!(robot.position.x, 0);
        assert_eq!(robot.position.y, 0);
    }

    #[test]
    fn path_multiple_up() {
        const ROBOT_NAME: &str = "Rusty";
        let robot = Robot::new(ROBOT_NAME, &Position::default());
        assert_eq!(robot.name(), ROBOT_NAME);
        let path = robot.path(&Direction::Up { steps: 4 });
        assert_eq!(path.len(), 4);
        assert_eq!(path.first(), Some(&Position { x: 0, y: 1 }));
        assert_eq!(path.get(1), Some(&Position { x: 0, y: 2 }));
        assert_eq!(path.get(2), Some(&Position { x: 0, y: 3 }));
        assert_eq!(path.get(3), Some(&Position { x: 0, y: 4 }));
    }

    #[test]
    fn path_multiple_down_left_right() {
        const ROBOT_NAME: &str = "Rusty";
        let robot = Robot::new(ROBOT_NAME, &Position::default());
        let path = robot.path(&Direction::Down);
        assert_eq!(path.len(), 1);
        assert_eq!(path.first(), Some(&Position { x: 0, y: -1 }));

        let path = robot.path(&Direction::Left);
        assert_eq!(path.len(), 1);
        assert_eq!(path.first(), Some(&Position { x: -1, y: 0 }));

        let path = robot.path(&Direction::Right);
        assert_eq!(path.len(), 1);
        assert_eq!(path.first(), Some(&Position { x: 1, y: 0 }));
    }

    #[test]
    fn move_robot_charge_battery_level() {
        fn deplete_battery(robot: &mut Robot) {
            for _ in 0..MAX_BATTERY_LEVEL {
                assert!(robot.move_robot(&Direction::Down).is_ok())
            }
            assert!(matches!(
                robot.move_robot(&Direction::Down),
                Err(MovementError::BatteryEmpty)
            ));
        }
        const ROBOT_NAME: &str = "Rusty";
        let mut robot = Robot::new(ROBOT_NAME, &Position::default());

        deplete_battery(&mut robot);
        robot.charge(MAX_BATTERY_LEVEL as i32);
        deplete_battery(&mut robot);
    }

    #[test]
    fn charge_increases_decreases() {
        let mut robot = Robot::new("", &Position::default());
        robot.battery_level = 20;

        assert_eq!(robot.charge(0), 0);
        assert_eq!(robot.battery_level, 20);

        assert_eq!(robot.charge(30), 30);
        assert_eq!(robot.battery_level, 50);

        assert_eq!(robot.charge(-20), -20);
        assert_eq!(robot.battery_level, 30);
    }

    #[test]
    fn charge_not_exceeds_limits() {
        let mut robot = Robot::new("", &Position::default());
        robot.battery_level = MAX_BATTERY_LEVEL - 10;

        assert_eq!(robot.charge(30), 10);
        assert_eq!(robot.battery_level, MAX_BATTERY_LEVEL);

        robot.battery_level = 10;

        assert_eq!(robot.charge(-30), -10);
        assert_eq!(robot.battery_level, 0);
    }

    #[test]
    fn charge_full_empty() {
        let mut robot = Robot::new("", &Position::default());
        robot.battery_level = MAX_BATTERY_LEVEL;
        assert_eq!(robot.charge(10), 0);
        assert_eq!(robot.battery_level, MAX_BATTERY_LEVEL);

        robot.battery_level = 0;
        assert_eq!(robot.charge(-10), 0);
        assert_eq!(robot.battery_level, 0);
    }

    #[test]
    fn charge_i32_limits() {
        let mut robot = Robot::new("", &Position::default());
        const HALF: u32 = MAX_BATTERY_LEVEL / 2;
        robot.battery_level = HALF;
        assert_eq!(robot.charge(i32::MIN), -(HALF as i32));
        assert_eq!(robot.battery_level, 0);

        robot.battery_level = HALF;
        assert_eq!(
            robot.charge(i32::MAX),
            MAX_BATTERY_LEVEL as i32 - HALF as i32
        );
        assert_eq!(robot.battery_level, MAX_BATTERY_LEVEL);
    }
}
