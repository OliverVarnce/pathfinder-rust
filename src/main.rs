mod input;
mod output;
mod paths;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: ./pathfinder [filename]");
        return ExitCode::from(1);
    }
    let file = &args[1];

    let bytes = match std::fs::read(file) {
        Ok(b) => b,
        Err(_) => {
            eprintln!("error: file {file} does not exist");
            return ExitCode::from(1);
        }
    };
    if bytes.is_empty() {
        eprintln!("error: file {file} is empty");
        return ExitCode::from(1);
    }

    let text = String::from_utf8_lossy(&bytes);
    let graph = match input::parse(&text) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };

    let found = paths::all_shortest_paths(&graph.weights);
    print!("{}", output::render(&graph, &found));
    ExitCode::SUCCESS
}
