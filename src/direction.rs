use clap::Subcommand;

#[derive(PartialEq, Subcommand, Debug)]
pub enum Direction {
    Up { steps: i32 },
    Down,
    Left,
    Right,
}
