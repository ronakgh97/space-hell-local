use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "space-hell",
    version = "1.0.0-beta",
    about = "Space Hell: a 2D arcade space shooter game with split mode support",
    long_about = ""
)]
pub struct ClientArgs {
    #[command(subcommand)]
    pub command: Option<ClientCommands>,
}

#[derive(Subcommand)]
pub enum ClientCommands {
    /// Play N Enjoy the game
    Play {
        /// Your player name
        #[arg(short, long, default_value = "Lonely_Player")]
        name: String,

        /// Start in fullscreen mode (default: false)
        #[arg(short, long, default_value = "false")]
        fullscreen: bool,

        // Optional world seed for procedural generation (default: random)
        #[arg(short, long)]
        world_seed: Option<u64>,
    },
}
