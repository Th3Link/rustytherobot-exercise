use crate::cli::{Cli, Command};
use crate::config::Config;
use crate::robot::{Movable, Robot};
use tracing::{error, info, warn};

pub fn run(cli: Cli) {
    let project_dir = directories::ProjectDirs::from("dev", "luehr", "rustytherobot");
    let state_json = project_dir
        .as_ref()
        .map(|p| p.data_dir().join("rustytherobot.json"));
    let config_toml = project_dir.map(|p| p.cache_dir().join("config.toml"));

    let data = config_toml.and_then(|path| {
        std::fs::read_to_string(&path)
            .inspect_err(|e| error!(error = %e, path = ?path, "Cannot load config from file"))
            .ok()
    });
    let config: Config = data
        .and_then(|data| {
            toml::from_str(&data)
                .inspect_err(|e| warn!(error = %e, "Cannot deserialize config"))
                .ok()
        })
        .unwrap_or_default();

    let mut robot: Option<Robot> = state_json
        .as_ref()
        .and_then(|path| {
            std::fs::read_to_string(path)
                .inspect_err(|e| warn!(error = %e, path = ?path, "Cannot load robot from file"))
                .ok()
        })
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
        state_json.and_then(|path| {
            serde_json::to_string_pretty(&robot)
                .inspect_err(|e| warn!(error = %e, "Cannot serialize robot"))
                .ok()
                .map(|data| {
                    std::fs::write(path, data)
                        .inspect_err(|e| warn!(error = %e, "Cannot write to json file"))
                })
        });
    }
}
