mod cli;
mod installer;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use colored::Colorize;
use std::env;

fn main() -> Result<()> {
    let cli = Cli::parse();
    let cwd = env::current_dir()?;

    match &cli.command {
        Some(Commands::Init { dir, agent }) => {
            let target = dir.clone().or(cli.dir).unwrap_or(cwd);
            installer::run_install(&target, agent)?;
        }
        Some(Commands::Audit { task }) => {
            let task_desc = task.as_deref().unwrap_or("General task inspection");
            println!(
                "{} Pre-Implementation Audit for: {}",
                "[mcp-auditor]".bold().cyan(),
                task_desc.bold().yellow()
            );
            println!(
                "\n{}\n1. Querying active MCP servers & tools...\n2. Inspecting local project components...\n3. Generating Component & MCP Reuse Report...\n",
                "Audit Status:".bold().underline()
            );
            println!("{}", include_str!("../skills/mcp-audit/SKILL.md"));
        }
        None => {
            let target = cli.dir.unwrap_or(cwd);
            installer::run_install(&target, &cli.agent)?;
        }
    }

    Ok(())
}
