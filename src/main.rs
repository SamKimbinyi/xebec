mod error;
mod scanner;
mod token;

use crate::scanner::Scanner;
use std::io;
use std::io::Write;
use std::process;
use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.len() {
        1 => run_prompt(),
        2 => {
            if let Err(e) = run_file(&args[1]) {
                eprintln!("Error reading file: {e}");
                process::exit(74);
            }
        }
        _ => {
            eprintln!("Usage: xebec [script]");
            process::exit(64);
        }
    }
}

fn run_prompt() {
    let mut line = String::new();
    loop {
        print!("> ");
        io::stdout().flush().unwrap();
        line.clear();

        let bytes_read = io::stdin().read_line(&mut line).unwrap();

        if bytes_read == 0 {
            break;
        }

        run(line.trim())
    }
}

fn run_file(path: &str) -> Result<(), io::Error> {
    let source = fs::read_to_string(path)?;
    run(&source);

    Ok(())
}

fn run(source: &str) {
    let tokens = Scanner::new(source).scan_tokens();

    for token in tokens {
        println!("{:?}", token)
    }
}
