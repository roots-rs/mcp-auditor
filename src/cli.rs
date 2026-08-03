use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "mcp-auditor",
    author,
    version,
    about = "Enforces pre-implementation MCP tool and component audits before writing code"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Target project directory (defaults to current directory)
    #[arg(short, long, global = true)]
    pub dir: Option<PathBuf>,

    /// Target agent platform: all | claude | antigravity | cursor
    #[arg(short, long, global = true, default_value = "all")]
    pub agent: String,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Initialize and install mcp-auditor skill & rules in a project workspace
    Init {
        /// Target project directory
        #[arg(short, long)]
        dir: Option<PathBuf>,

        /// Target agent platform: all | claude | antigravity | cursor
        #[arg(short, long, default_value = "all")]
        agent: String,
    },
    /// Perform a dry-run local audit inspection for a given task description
    Audit {
        /// Task description to inspect against workspace components
        task: Option<String>,
    },
}
