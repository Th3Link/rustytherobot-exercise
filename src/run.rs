use crate::cli::{Cli, Command};
use crate::direction::Direction;
use crate::robot::{Movable, Robot};
use tracing::{info, warn};

pub fn run(cli: Cli) {
    let path = "/home/marc/rustytherobot.json";

    let mut robot: Option<Robot> = std::fs::read_to_string(path)
        .inspect_err(|e| warn!(error = %e, path = path, "Cannot load robot from file"))
        .ok()
        .and_then(|data| {
            serde_json::from_str(&data)
                .inspect_err(|e| warn!(error = %e, "Cannot deserialize robot"))
                .ok()
        });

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
        serde_json::to_string_pretty(&robot)
            .inspect_err(|e| warn!(error = %e, "Cannot serialize robot"))
            .ok()
            .map(|data| {
                std::fs::write(path, data)
                    .inspect_err(|e| warn!(error = %e, "Cannot write to json file"))
            });
    }
}
