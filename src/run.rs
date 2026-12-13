use crate::cli::{Cli, Command};
use crate::config::Config;
use crate::robot::{Movable, Robot};
use tracing::{info, warn};

pub fn run(cli: Cli) {
    let config = Config::load()
        .inspect_err(|e| warn!(error = %e, "could not load config"))
        .unwrap_or_default();
    let mut robot = Robot::load()
        .inspect_err(|e| warn!(error = %e, "could not load robot"))
        .ok();

    match cli.command {
        Command::Create { name } => {
            info!(name = name, "called create command");
            if robot.is_none() {
                robot.replace(Robot::new(&name));
            } else {
                warn!("We are currently limited to one robot and that already exist");
            }
        }
        Command::Rename { name, new_name } => {
            info!(name = name, new_name = new_name, "called rename command");
            match robot.as_mut() {
                Some(robot) if robot.name() == name => {
                    robot.rename(&new_name);
                }
                Some(_) => {
                    warn!("Robot name does not match");
                }
                None => {
                    warn!("THere is no robot");
                }
            }
        }
        Command::Move { name, direction } => {
            match robot.as_mut() {
                Some(robot) if robot.name() == name => {
                    robot
                        .move_robot(&direction, None)
                        .inspect_err(|e| warn!(error = ?e, "Cannot move robot"))
                        .ok();
                    if robot.position().0 > config.world_size_x
                        || robot.position().1 > config.world_size_y
                    {
                        panic!("robot is out of the world")
                    }
                }
                Some(_) => {
                    warn!("Robot name does not match");
                }
                None => {
                    warn!("There is no robot");
                }
            }

            info!(name = name, direction = ?direction, "called move command");
        }
        Command::Info => match robot.as_ref() {
            Some(robot) => info!(robot = %robot),
            None => info!("There is no robot"),
        },
    }

    if let Some(robot) = robot {
        robot
            .store()
            .inspect_err(|e| warn!(error = %e, "could not store robot"))
            .ok();
    }
}
