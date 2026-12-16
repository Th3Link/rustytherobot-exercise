use clap::Parser;
use rustytherobot::cli::Cli;
use rustytherobot::run::run;
use tracing::warn;
use tracing_subscriber::EnvFilter;

fn main() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    tracing::info!("rusty the robot main has started");
    let cli = Cli::parse();
    run(cli)
        .inspect_err(|e| warn!(error = %e, "run returned with error"))
        .ok();
}
