use std::fs;

use clap::Parser;

use anyhow::Result;

fn run_file(path: String) -> Result<()> {
    let content = fs::read_to_string(path)?;
    run(content)
}

fn run(_source: String) -> Result<()> {
    todo!()
}

fn run_prompt() -> Result<()> {
    todo!();
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    script: Option<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if let Some(script) = cli.script {
        run_file(script)
    } else {
        run_prompt()
    }
}
