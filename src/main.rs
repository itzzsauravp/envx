mod adapters;
mod error;
mod helpers;
mod utils;

use arboard::Clipboard;
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "envx", version, about = "Protect your local secrets")]
struct Cli {
    #[arg(short, long)]
    name: Option<String>,

    #[command(subcommand)]
    command: Actions,
}

#[derive(Subcommand, Debug)]
enum Actions {
    Redact,
    Unredact,
    Get { var: String },
    Clip { var: String },
}

const TEST_ENV_FILE: &'static str = "./.env";

fn main() -> Result<(), error::index::EnvxError> {
    let cli = Cli::parse();
    let mut content = utils::common::collect_env(TEST_ENV_FILE)?;
    let mut ctx = Clipboard::new()?;

    match cli.command {
        Actions::Redact => utils::common::redact_env(&mut content, TEST_ENV_FILE)?,
        Actions::Unredact => utils::common::unredact_env(&mut content, TEST_ENV_FILE)?,
        Actions::Get { var } => utils::common::get_env(content, var, TEST_ENV_FILE)?,
        Actions::Clip { var } => utils::common::clip_env(content, var, TEST_ENV_FILE, &mut ctx)?,
    }

    Ok(())
}
