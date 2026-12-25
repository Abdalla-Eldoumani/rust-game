//! CLI entry for the Rust learning game.

use anyhow::Result;
use clap::{Parser, Subcommand};
use rust_game::engine::{self, Command as EngineCommand};

#[derive(Parser)]
#[command(name = "rust-game")]
#[command(version, about = "Learn Rust by solving real exercises")]
struct Cli {
    #[arg(long)]
    lessons: Option<String>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Every lesson, and which ones are open
    List,
    /// Make your own copy of a lesson to work on
    Start { id: String },
    /// Open your copy in $EDITOR
    Open { id: String },
    /// Run the lesson's tests on your copy
    Check {
        id: String,
        /// Seconds the tests get before they're stopped
        #[arg(long)]
        timeout: Option<u64>,
    },
    Hint { id: String },
    /// Lessons, attempts and points so far
    Progress,
    /// Throw your copy of a lesson away
    Reset { id: String },
    /// Run every lesson's tests, on your copy or on the starter if you have none
    CheckAll,
    /// Check that every lesson folder has what it needs
    Validate,
    /// Print the official solution
    Solution { id: String },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let lessons_root = cli.lessons.unwrap_or_else(|| "lessons".to_string());
    let cmd = match cli.command {
        Commands::List => EngineCommand::List,
        Commands::Start { id } => EngineCommand::Start { id },
        Commands::Open { id } => EngineCommand::Open { id },
        Commands::Check { id, timeout } => EngineCommand::Check { id, timeout },
        Commands::Hint { id } => EngineCommand::Hint { id },
        Commands::Progress => EngineCommand::Progress,
        Commands::Reset { id } => EngineCommand::Reset { id },
        Commands::CheckAll => EngineCommand::CheckAll,
        Commands::Validate => EngineCommand::Validate,
        Commands::Solution { id } => EngineCommand::Solution { id },
    };
    engine::run(lessons_root, cmd)
}
