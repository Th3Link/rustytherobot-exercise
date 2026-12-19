mod tile;

#[cfg(test)]
mod tests;

use crate::position::Position;
use crate::robot::{Movable, Robot};
use crate::{config::Config, direction::Direction};
use rand::{rng, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Display;
use thiserror::Error;
use tile::Tile;

#[derive(Debug, Error)]
pub enum Error {
    #[error("could not work out project dirs")]
    ProjectDirs,
    #[error("cound not create directory")]
    Io(#[from] std::io::Error),
    #[error("json invalid")]
    Ron(#[from] ron::de::SpannedError),
    #[error("robot already exists")]
    RobotAleadyExists,
    #[error("robot {0} does not exists")]
    RobotNotExisting(String),
    #[error("cannot move robot")]
    MovementError(#[from] crate::robot::MovementError),
    #[error("cannot move tile is occupied")]
    TileOccupied,
}

#[derive(Debug, Deserialize, Serialize, Default)]
pub struct World {
    robots: Vec<Robot>,
    tiles: HashMap<Position, Tile>,
    config: Config,
}

impl Display for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for robot in &self.robots {
            writeln!(f, "{robot}")?;
        }
        writeln!(f)?;
        for y in (0..self.config.world_size_y).rev() {
            for x in 0..self.config.world_size_x {
                let position = Position { x, y };
                let tile = self.tiles.get(&position);
                let robot = self
                    .robots
                    .iter()
                    .find(|robot| robot.position() == position);
                match (tile, robot) {
                    (_, Some(_)) => write!(f, "R ")?,
                    (Some(Tile::Wall), _) => write!(f, "W ")?,
                    (Some(Tile::Chargepad), _) => write!(f, "C ")?,
                    _ => write!(f, "  ")?,
                }
            }
            writeln!(f)?;
        }

        Ok(())
    }
}

impl World {
    pub fn new(config: Config) -> Self {
        let mut world = Self {
            config,
            ..Self::default()
        };

        let width = world.config.world_size_x;
        let height = world.config.world_size_y;
        let horizontal =
            (0..width).flat_map(|x| [Position { x, y: 0 }, Position { x, y: height - 1 }]);
        let vertical =
            (1..height - 1).flat_map(|y| [Position { x: 0, y }, Position { x: width - 1, y }]);

        world
            .tiles
            .extend(horizontal.chain(vertical).map(|pos| (pos, Tile::Wall)));

        let inner_tiles =
            ((world.config.world_size_x - 2) * (world.config.world_size_y - 2)) as usize;
        let wall_count = (inner_tiles as f64 * world.config.wall_ratio).round() as usize;
        let chargepad_count = (inner_tiles as f64 * world.config.chargepad_ratio).round() as usize;

        let mut random_tiles: Vec<_> = (1..width - 1)
            .flat_map(|x| (1..height - 1).map(move |y| Position { x, y }))
            .collect();

        let rng = &mut rng();
        random_tiles.shuffle(rng);

        for (tile, count) in [(Tile::Wall, wall_count), (Tile::Chargepad, chargepad_count)] {
            world.tiles.extend(
                (0..count)
                    .map_while(|_| random_tiles.pop())
                    .map(|pos| (pos, tile.clone())),
            );
        }

        world
    }

    pub fn load() -> Result<Self, Error> {
        let project_dirs = directories::ProjectDirs::from("dev", "luehr", "rustytherobot")
            .ok_or(Error::ProjectDirs)?;
        let data_dir = project_dirs.data_dir();

        std::fs::create_dir_all(data_dir)?;

        let path = data_dir.join("rustytherobot.ron");
        let data = std::fs::read_to_string(&path)?;
        Ok(ron::from_str(&data)?)
    }

    pub fn store(&self) -> anyhow::Result<()> {
        let project_dirs = directories::ProjectDirs::from("dev", "luehr", "rustytherobot")
            .ok_or(Error::ProjectDirs)?;
        let data_dir = project_dirs.data_dir();

        std::fs::create_dir_all(data_dir)?;

        let path = data_dir.join("rustytherobot.ron");
        let data = ron::to_string(self)?;
        std::fs::write(path, data)?;
        Ok(())
    }

    pub fn create_robot(&mut self, name: &str) -> Result<(), Error> {
        if self.find_robot(name).is_some() {
            return Err(Error::RobotAleadyExists);
        }
        self.robots.push(Robot::new(
            name,
            &Position {
                x: self.config.world_size_x / 2,
                y: self.config.world_size_y / 2,
            },
        ));
        Ok(())
    }

    pub fn delete_robot(&mut self, name: &str) {
        self.robots.retain(|robot| robot.name() != name);
    }

    fn find_robot(&self, name: &str) -> Option<&Robot> {
        self.robots.iter().find(|robot| robot.name() == name)
    }

    fn find_robot_mut(&mut self, name: &str) -> Option<&mut Robot> {
        self.robots.iter_mut().find(|robot| robot.name() == name)
    }
    pub fn transfer_charge(&mut self, name: &str) -> Result<(), Error> {
        let robot = self
            .find_robot(name)
            .ok_or_else(|| Error::RobotNotExisting(String::from(name)))?;
        let position = robot.position();
        let battery_level = robot.battery_level();
        let robot_to_charge = self
            .robots
            .iter()
            .filter(|robot| robot.position().distance(&position) == 1)
            .count();
        let battery_level_per_robot = (battery_level / 2)
            .checked_div(robot_to_charge as u32)
            .unwrap_or(0);
        tracing::info!(battery_level_per_robot = battery_level_per_robot);
        let total_charged: i32 = self
            .robots
            .iter_mut()
            .filter(|robot| robot.position().distance(&position) == 1)
            .map(|robot| robot.charge(battery_level_per_robot as i32))
            .sum();
        tracing::info!(total_charged = total_charged);
        self.find_robot_mut(name)
            .ok_or_else(|| Error::RobotNotExisting(String::from(name)))?
            .charge(-total_charged);
        Ok(())
    }
    pub fn attack_robot(&mut self, name: &str, power: u32) -> Result<(), Error> {
        let robot = self
            .find_robot_mut(name)
            .ok_or_else(|| Error::RobotNotExisting(String::from(name)))?;
        let position = robot.position();
        let damage = robot.attack(power);

        self.robots
            .iter_mut()
            .filter(|robot| robot.position().distance(&position) == 1)
            .for_each(|robot| robot.take_damage(damage));
        Ok(())
    }
    pub fn repair_robot(&mut self, name: &str) -> Result<(), Error> {
        let robot = self
            .find_robot_mut(name)
            .ok_or_else(|| Error::RobotNotExisting(String::from(name)))?;
        let position = robot.position();
        robot.repair()?;

        self.robots
            .iter_mut()
            .filter(|robot| robot.position().distance(&position) == 1)
            .for_each(|robot| robot.get_repaired());
        Ok(())
    }
    pub fn move_robot(&mut self, name: &str, direction: &Direction) -> Result<(), Error> {
        // check for collisions
        // 1. find robot with name
        // 2. get paths
        // 3. check for collisions
        // 4. return error
        self.find_robot(name)
            .ok_or_else(|| Error::RobotNotExisting(String::from(name)))?
            .path(direction)
            .iter()
            .all(|position| !self.is_wall(position) && !self.is_occupied_by_robot(position))
            .then_some(())
            .ok_or(Error::TileOccupied)?;

        let robot = self
            .find_robot_mut(name)
            .ok_or_else(|| Error::RobotNotExisting(String::from(name)))?;
        robot.move_robot(direction)?;
        let position = robot.position();

        // check for chargepads
        if self.is_near_chargepad(&position) {
            self.find_robot_mut(name)
                .ok_or_else(|| Error::RobotNotExisting(String::from(name)))?
                .charge(crate::robot::MAX_BATTERY_LEVEL as i32);
        }
        Ok(())
    }
    fn is_wall(&self, position: &Position) -> bool {
        self.tiles
            .get(position)
            .is_some_and(|tile| *tile == Tile::Wall)
    }
    fn is_occupied_by_robot(&self, position: &Position) -> bool {
        self.robots
            .iter()
            .any(|robot| robot.position() == *position)
    }
    fn is_near_chargepad(&self, position: &Position) -> bool {
        self.tiles
            .iter()
            .any(|(p, tile)| *tile == Tile::Chargepad && position.distance(p) <= 1)
    }
}
