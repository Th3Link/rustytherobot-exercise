mod tile;

use std::collections::HashMap;
use std::fmt::Display;

use rand::random;
use rand::{rng, seq::SliceRandom};

pub use tile::Tile;

use crate::position::Position;
use crate::robot::{Movable, Robot};
use crate::{config::Config, direction::Direction};
use serde::{Deserialize, Serialize};
use thiserror::Error;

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
    #[error("robot {name} does not exists")]
    RobotNotExisting { name: String },
    #[error("cannot move robot")]
    MovementError(#[from] crate::robot::MovementError),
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
        for x in 0..self.config.world_size_x {
            for y in 0..self.config.world_size_y {
                match self.tiles.get(&Position { x, y }) {
                    Some(Tile::Wall) => write!(f, "W ")?,
                    Some(Tile::Chargepad) => write!(f, "C ")?,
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

        let mut random_tiles: Vec<_> = (0..width)
            .flat_map(|x| (0..height).map(move |y| Position { x, y }))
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
        self.robots.push(Robot::new(name));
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

    pub fn move_robot(&mut self, name: &str, direction: &Direction) -> Result<(), Error> {
        let robot = self.find_robot_mut(name).ok_or(Error::RobotNotExisting {
            name: String::from(name),
        })?;
        robot.move_robot(direction)?;
        Ok(())
    }
}
