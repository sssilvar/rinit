mod tools;

use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(name = "rinit", version, about = "Codebase context for LLMs")]
struct Cli {
    /// Root path to analyze
    #[arg(value_name = "PATH", default_value = ".")]
    path: PathBuf,
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = tools::codebase::run(&cli.path) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
