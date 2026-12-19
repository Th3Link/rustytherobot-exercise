use crate::direction::Direction;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    New,
    Create {
        name: String,
    },
    Delete {
        name: String,
    },
    Rename {
        name: String,
        new_name: String,
    },
    Move {
        name: String,
        #[command(subcommand)]
        direction: Direction,
    },
    Info,
    TransferCharge {
        name: String,
    },
    Attack {
        name: String,
        power: u32,
    },
    Repair {
        name: String,
    },
}
