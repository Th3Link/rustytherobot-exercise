use crate::cli::{Cli, Command};
use crate::direction::Direction;
use crate::robot::{Movable, Robot};
use tracing::{info, warn};

pub fn run(cli: Cli) {
    match cli.command {
        Command::Create { name } => {
            info!(name = name, "called create command");
            let _robot = Robot::new(&name);
        }
        Command::Rename { name, new_name } => {
            info!(name = name, new_name = new_name, "called rename command");
        }
        Command::Move { name, direction } => {
            info!(name = name, direction = ?direction, "called move command");
        }
    }
}
