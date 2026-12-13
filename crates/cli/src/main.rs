use clap::{Parser, Subcommand};
use winfix_core::SHOW_FILE_EXTENSIONS;

#[derive(Parser)]
#[command(version, about = "Reversible Windows debloat + tweaks")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Show whether each tweak is applied
    Status,
}

fn main() -> std::io::Result<()> {
    let cli = Cli::parse();

    match cli.cmd {
        Cmd::Status => {
            let t = &SHOW_FILE_EXTENSIONS;
            let state = if t.is_applied()? { "applied" } else { "not applied" };
            println!("{:<24} {state}", t.id);
        }
    }
    Ok(())
}
