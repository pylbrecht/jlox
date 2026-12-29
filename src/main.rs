use std::fs;
use std::io;
use std::io::Write;

use clap::Parser;

use anyhow::Result;

use crate::scanner::Scanner;

pub mod scanner;
pub mod token;

static mut _HAD_ERROR: bool = false;

#[allow(dead_code)]
pub fn error(line: usize, message: String) {
    report(line, "".to_string(), message);
}

#[allow(dead_code)]
fn report(line: usize, location: String, message: String) {
    eprintln!("[line {line}] Error {location}: {message}");
}

fn run_file(path: String) -> Result<()> {
    let content = fs::read_to_string(path)?;
    run(content)
}

fn run(source: String) -> Result<()> {
    let mut scanner = Scanner::new(source);
    let tokens = scanner.scan_tokens();

    for token in tokens {
        println!("{token}");
    }

    Ok(())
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
