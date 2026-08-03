use anyhow::{Context, Result};
use colored::Colorize;
use std::fs;
use std::path::Path;

const SKILL_MD: &str = include_str!("../skills/mcp-audit/SKILL.md");
const AGENTS_MD: &str = include_str!("../templates/AGENTS.md");
const PLUGIN_JSON: &str = include_str!("../.claude-plugin/plugin.json");

pub fn run_install(target_dir: &Path, agent: &str) -> Result<()> {
    println!(
        "{} Installing {} for target: {}",
        "[mcp-auditor]".bold().cyan(),
        "@roots-rs/mcp-auditor".bold().green(),
        agent.bold().yellow()
    );

    let agent_lower = agent.to_lowercase();

    if agent_lower == "claude" || agent_lower == "all" {
        install_claude(target_dir)?;
    }

    if agent_lower == "antigravity" || agent_lower == "gemini" || agent_lower == "all" {
        install_antigravity(target_dir)?;
    }

    if agent_lower == "cursor" || agent_lower == "all" {
        install_cursor(target_dir)?;
    }

    install_agents_md(target_dir)?;

    println!(
        "{} Setup complete for target directory: {}",
        "✓".bold().green(),
        target_dir.display()
    );

    Ok(())
}

fn install_claude(target_dir: &Path) -> Result<()> {
    let plugin_dir = target_dir.join(".claude-plugin");
    fs::create_dir_all(&plugin_dir)
        .with_context(|| format!("Failed to create directory: {}", plugin_dir.display()))?;
    fs::write(plugin_dir.join("plugin.json"), PLUGIN_JSON)?;

    let skill_dir = target_dir.join("skills").join("mcp-audit");
    fs::create_dir_all(&skill_dir)
        .with_context(|| format!("Failed to create directory: {}", skill_dir.display()))?;
    fs::write(skill_dir.join("SKILL.md"), SKILL_MD)?;

    println!(
        "  {} Installed Claude Code layout (.claude-plugin/ & skills/mcp-audit/)",
        "✓".bold().green()
    );
    Ok(())
}

fn install_antigravity(target_dir: &Path) -> Result<()> {
    let skill_dir = target_dir.join(".agents").join("skills").join("mcp-audit");
    fs::create_dir_all(&skill_dir)
        .with_context(|| format!("Failed to create directory: {}", skill_dir.display()))?;
    fs::write(skill_dir.join("SKILL.md"), SKILL_MD)?;

    println!(
        "  {} Installed Antigravity skill (.agents/skills/mcp-audit/)",
        "✓".bold().green()
    );
    Ok(())
}

fn install_cursor(target_dir: &Path) -> Result<()> {
    let cursor_rules_path = target_dir.join(".cursorrules");
    let rule_snippet = "\n# MCP Auditor Rule\nUse /mcp-audit <task> or perform a mandatory pre-implementation audit of MCP tools and existing project components before writing code.\n";

    if cursor_rules_path.exists() {
        let mut existing = fs::read_to_string(&cursor_rules_path)?;
        existing.push_str(rule_snippet);
        fs::write(&cursor_rules_path, existing)?;
    } else {
        fs::write(&cursor_rules_path, rule_snippet)?;
    }

    println!(
        "  {} Configured Cursor rules (.cursorrules)",
        "✓".bold().green()
    );
    Ok(())
}

fn install_agents_md(target_dir: &Path) -> Result<()> {
    let agents_md_path = target_dir.join("AGENTS.md");

    if agents_md_path.exists() {
        let mut existing = fs::read_to_string(&agents_md_path)?;
        existing.push_str("\n\n");
        existing.push_str(AGENTS_MD);
        fs::write(&agents_md_path, existing)?;
        println!(
            "  {} Appended rules to existing AGENTS.md",
            "✓".bold().green()
        );
    } else {
        fs::write(&agents_md_path, AGENTS_MD)?;
        println!("  {} Created AGENTS.md", "✓".bold().green());
    }

    Ok(())
}
