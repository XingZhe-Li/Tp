use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "tp",
    version = "0.1.0",
    about = "A CLI tool for quick directory jumping with bookmarks",
    author = "tp contributors"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Add a bookmark for the current or specified directory
    #[command(visible_alias = "a")]
    Add {
        /// Bookmark name (letters, numbers, underscores only)
        name: String,
        /// Directory path (defaults to current directory)
        path: Option<String>,
    },
    /// Output the path of a bookmark (for shell integration)
    #[command(visible_alias = "g")]
    Go {
        /// Bookmark name (opens interactive picker if omitted)
        name: Option<String>,
    },
    /// Open a bookmark in the file manager
    #[command(visible_alias = "o")]
    Open {
        /// Bookmark name (opens current directory if omitted)
        name: Option<String>,
    },
    /// Jump back to the previous location
    #[command(visible_alias = "b")]
    Back,
    /// List all bookmarks
    #[command(visible_alias = "ls")]
    List,
    /// Remove a bookmark
    #[command(visible_alias = "rm")]
    Remove {
        /// Bookmark name to remove
        name: String,
        /// Skip confirmation
        #[arg(short, long)]
        force: bool,
    },
    /// Edit the marks configuration file
    #[command(visible_alias = "e")]
    Edit,
    /// Import bookmarks from a file
    Import {
        /// Path to import file (JSON or TOML)
        path: String,
    },
    /// Export bookmarks to a file (JSON) or stdout
    Export {
        /// Path to export file (prints to stdout if omitted)
        path: Option<String>,
    },
    /// Remove bookmarks with invalid paths
    Clean {
        /// Show what would be removed without removing
        #[arg(short, long)]
        dry_run: bool,
    },
    /// Output shell integration code
    #[command(visible_alias = "sh")]
    ShellIntegration {
        /// Shell type: bash, zsh, fish, or cmd
        shell: Option<String>,
    },
}
