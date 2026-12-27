use clap::Parser;

fn run_file(_path: String) {
    todo!();
}

fn run_prompt() {
    todo!();
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    script: Option<String>,
}

fn main() {
    let cli = Cli::parse();

    if let Some(script) = cli.script {
        run_file(script);
    } else {
        run_prompt();
    }
}
