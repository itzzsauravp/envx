mod adapters;
mod helpers;
mod utils;

use clap::{Parser, Subcommand};
use std::io;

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
}

fn main() -> io::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Actions::Cpy => println!("Copying secrets..."),
        Actions::Seal => {
            let mut content = utils::common::collect_env("./.env")?;
            utils::common::redact_env(&mut content, "./.env")?;
        }
        Actions::Open => {
            let mut content = utils::common::collect_env("./.env")?;
            utils::common::unredact_env(&mut content, "./.env")?;
        }
    }

    Ok(())
}
