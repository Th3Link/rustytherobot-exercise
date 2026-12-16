mod wall;

use std::fmt::Display;

pub use wall::Wall;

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
    Json(#[from] serde_json::Error),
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
}

impl Display for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for robot in &self.robots {
            writeln!(f, "{robot}")?;
        }
        Ok(())
    }
}

impl World {
    pub fn new(_config: Config) -> Self {
        Self::default()
    }

    pub fn load() -> Result<Self, Error> {
        let project_dirs = directories::ProjectDirs::from("dev", "luehr", "rustytherobot")
            .ok_or(Error::ProjectDirs)?;
        let data_dir = project_dirs.data_dir();

        std::fs::create_dir_all(data_dir)?;

        let path = data_dir.join("rustytherobot.json");
        let data = std::fs::read_to_string(&path)?;
        Ok(serde_json::from_str(&data)?)
    }

    pub fn store(&self) -> anyhow::Result<()> {
        let project_dirs = directories::ProjectDirs::from("dev", "luehr", "rustytherobot")
            .ok_or(Error::ProjectDirs)?;
        let data_dir = project_dirs.data_dir();

        std::fs::create_dir_all(data_dir)?;

        let path = data_dir.join("rustytherobot.json");
        let data = serde_json::to_string_pretty(self)?;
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
        for robot in &self.robots {
            if robot.name() == name {
                return Some(robot);
            }
        }
        None
    }

    fn find_robot_mut(&mut self, name: &str) -> Option<&mut Robot> {
        for robot in &mut self.robots {
            if robot.name() == name {
                return Some(robot);
            }
        }
        None
    }

    pub fn move_robot(&mut self, name: &str, direction: &Direction) -> Result<(), Error> {
        let robot = self.find_robot_mut(name).ok_or(Error::RobotNotExisting {
            name: String::from(name),
        })?;
        robot.move_robot(direction)?;
        Ok(())
    }
}
