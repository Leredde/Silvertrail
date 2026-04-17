mod core;
mod path;
mod ui;

use clap::Parser;
use path::Path;

fn main() -> Result<(), anyhow::Error> {
    let cli = Cli::parse();
    let config_path = cli.config;

    let path = Path::build(&config_path).expect("Unable to load the path");
    let weight = ui::get_weight()?;
    let pace = ui::get_pace()?;

    core::compute_trail(weight, pace, path);

    Ok(())
}

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[arg(long, short, value_name = "FILE_PATH", default_value = "climb.toml")]
    config: String,
}
