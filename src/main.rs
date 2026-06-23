mod adapters;
mod error;
mod helpers;
mod utils;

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
    Cpy,
    Seal,
    Open,
    Show { var: String },
}

const TEST_ENV_FILE: &'static str = "./.env";

fn main() -> Result<(), error::index::EnvxError> {
    let cli = Cli::parse();
    let mut content = utils::common::collect_env(TEST_ENV_FILE)?;

    match cli.command {
        Actions::Cpy => println!("Copying secrets..."),
        Actions::Seal => {
            utils::common::redact_env(&mut content, TEST_ENV_FILE)?;
        }
        Actions::Open => {
            utils::common::unredact_env(&mut content, TEST_ENV_FILE)?;
        }
        Actions::Show { var } => {
            utils::common::show_env(content, var, TEST_ENV_FILE)?;
        }
    }

    Ok(())
}
