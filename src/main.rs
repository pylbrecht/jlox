use std::fs;
use std::io;
use std::io::Write;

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
    let mut line = String::new();
    loop {
        line.clear();
        print!("> ");
        io::stdout().flush()?;
        match io::stdin().read_line(&mut line)? {
            0 => break,
            _ => run(line.clone())?,
        }
    }

    Ok(())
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
