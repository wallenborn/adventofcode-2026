mod day_1;
mod day_2;

use std::env;
use std::path::PathBuf;
use std::process;

#[derive(Debug)]
struct Config {
    day: u8,
    level: String,
    input: PathBuf,
}

impl Config {
    fn parse(args: &[String]) -> Result<Config, String> {
        let [day, level, input] = args else {
            return Err(format!("expected 3 arguments, got {}", args.len()));
        };

        let day = day
            .parse()
            .map_err(|e| format!("invalid day '{day}': {e}"))?;

        Ok(Config {
            day,
            level: level.clone(),
            input: PathBuf::from(input),
        })
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let config = Config::parse(&args).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        eprintln!("usage: cargo run -- <day> <level> <input-file>");
        process::exit(2);
    });

    println!(
        "day {:02}, level {}, input {}",
        config.day,
        config.level,
        config.input.display()
    );

    let input = std::fs::read_to_string(&config.input).unwrap_or_else(|e| {
        eprintln!("error: cannot read {}: {e}", config.input.display());
        process::exit(1);
    });

    let result = match (config.day, config.level.as_str()) {
        (1, "easy") => day_1::easy(&input),
        (1, "hard") => day_1::hard(&input),
        (2, "easy") => day_2::easy(&input),
        (2, "hard") => day_2::hard(&input),
        (day, level) => {
            eprintln!("error: no solution for day {day}, level {level}");
            process::exit(2);
        }
    };
    println!("Result is {result}");
}
