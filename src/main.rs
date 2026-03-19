//! Entry point and configuration for minigrep.
//!
//! Usage: minigrep <query> <file_path> [true|1]
//!
//! Case sensitivity is controlled by:
//!   - A CLI flag as the 3rd argument ("true" or "1")
//!   - The IGNORE_CASE environment variable
//!   CLI takes precedence over the environment variable.

use std::env;
use std::error::Error;
use std::fs;
use std::process;

use minigrep::{search, search_case_insensitive};

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        // eprintln! writes to stderr, keeping stdout clean for piping
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        // Env var is set = ignore case, regardless of its value
        let ignore_case_env = env::var("IGNORE_CASE").is_ok();

        // Optional 3rd argument: "true" or "1" enables case-insensitive search
        let ignore_case_cli = args
            .get(3)
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        // CLI flag wins; falls back to env var if no flag provided
        let ignore_case = if ignore_case_cli {
            ignore_case_cli
        } else {
            ignore_case_env
        };

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

fn run(config: Config) -> Result<(), Box<dyn Error>> {
    // Box<dyn Error> allows returning any error type without knowing it at compile time
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
}
