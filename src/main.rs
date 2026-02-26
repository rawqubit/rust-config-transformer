use anyhow::{anyhow, Result};
use clap::{Parser, ValueEnum};
use colored::*;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Input file path
    #[arg(short, long)]
    input: PathBuf,

    /// Output file path
    #[arg(short, long)]
    output: PathBuf,

    /// Input format (json, yaml, toml)
    #[arg(short = 'f', long, value_enum)]
    from: Option<Format>,

    /// Output format (json, yaml, toml)
    #[arg(short = 't', long, value_enum)]
    to: Option<Format>,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Format {
    Json,
    Yaml,
    Toml,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let input_format = cli.from.or_else(|| get_format_from_path(&cli.input))
        .ok_or_else(|| anyhow!("Could not determine input format. Please specify with --from."))?;

    let output_format = cli.to.or_else(|| get_format_from_path(&cli.output))
        .ok_or_else(|| anyhow!("Could not determine output format. Please specify with --to."))?;

    let input_content = fs::read_to_string(&cli.input)?;

    let value: Value = match input_format {
        Format::Json => serde_json::from_str(&input_content)?,
        Format::Yaml => serde_yaml::from_str(&input_content)?,
        Format::Toml => toml::from_str(&input_content)?,
    };

    let output_content = match output_format {
        Format::Json => serde_json::to_string_pretty(&value)?,
        Format::Yaml => serde_yaml::to_string(&value)?,
        Format::Toml => toml::to_string_pretty(&value)?,
    };

    fs::write(&cli.output, output_content)?;

    println!(
        "{} Converted {} ({:?}) to {} ({:?})",
        "Success:".green().bold(),
        cli.input.display().to_string().yellow(),
        input_format,
        cli.output.display().to_string().yellow(),
        output_format
    );

    Ok(())
}

fn get_format_from_path(path: &PathBuf) -> Option<Format> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .and_then(|ext| match ext.to_lowercase().as_str() {
            "json" => Some(Format::Json),
            "yaml" | "yml" => Some(Format::Yaml),
            "toml" => Some(Format::Toml),
            _ => None,
        })
}

impl std::fmt::Debug for Format {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Format::Json => write!(f, "JSON"),
            Format::Yaml => write!(f, "YAML"),
            Format::Toml => write!(f, "TOML"),
        }
    }
}
