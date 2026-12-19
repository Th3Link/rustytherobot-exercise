use crate::cli::{Cli, Command};
use crate::config::Config;
use crate::world::World;
use tracing::{info, warn};

pub fn run(cli: Cli) -> anyhow::Result<()> {
    let config = Config::load()
        .inspect_err(|e| warn!(error = %e, "could not load config"))
        .unwrap_or_default();
    let mut world = World::load()
        .inspect_err(|e| warn!(error = %e, "could not load robot"))
        .unwrap_or(World::new(config.clone()));

    match cli.command {
        Command::New => {
            world = World::new(config);
            info!("created new world");
        }
        Command::Create { name } => {
            info!(name = name, "called create command");
            world.create_robot(&name)?;
        }
        Command::Delete { name } => {
            info!(name = name, "called create command");
            world.delete_robot(&name);
        }
        Command::Rename { name, new_name } => {
            info!(name = name, new_name = new_name, "called rename command");
        }
        Command::Move { name, direction } => {
            info!(name = name, direction = ?direction, "called move command");
            world.move_robot(&name, &direction)?;
        }
        Command::Info => {}
        Command::TransferCharge { name } => {
            info!(name = name, "called tranfer charge command");
            world.transfer_charge(&name)?;
        }
        Command::Attack { name, power } => {
            info!(name = name, "called power command");
            world.attack_robot(&name, power)?;
        }
        Command::Repair { name } => {
            info!(name = name, "called repair command");
            world.repair_robot(&name)?;
        }
    }
    info!(world = %world);
    world
        .store()
        .inspect_err(|e| warn!(error = %e, "could not store world"))
        .ok();
    Ok(())
}
