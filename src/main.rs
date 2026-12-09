mod day_1;
mod day_2;
mod day_3;
mod day_4;
mod day_5;

use std::env;
use std::path::PathBuf;
use std::process;

#[derive(Debug)]
struct Config {
    day: u8,
    level: String,
}

impl Config {
    fn parse(args: &[String]) -> Result<Config, String> {
        let [day, level] = args else {
            return Err(format!("expected 2 arguments, got {}", args.len()));
        };

        let day = day
            .parse()
            .map_err(|e| format!("invalid day '{day}': {e}"))?;

        Ok(Config {
            day,
            level: level.clone(),
        })
    }

    fn input(&self) -> PathBuf {
        PathBuf::from(format!("inputs/{:02}/{}_input.txt", self.day, self.level))
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let config = Config::parse(&args).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        eprintln!("usage: cargo run -- <day> <level>");
        process::exit(2);
    });

    let input_path = config.input();

    println!(
        "day {:02}, level {}, input {}",
        config.day,
        config.level,
        input_path.display()
    );

    let input = std::fs::read_to_string(&input_path).unwrap_or_else(|e| {
        eprintln!("error: cannot read {}: {e}", input_path.display());
        process::exit(1);
    });

    let result = match (config.day, config.level.as_str()) {
        (1, "easy") => day_1::easy(&input),
        (1, "hard") => day_1::hard(&input),
        (2, "easy") => day_2::easy(&input),
        (2, "hard") => day_2::hard(&input),
        (3, "easy") => day_3::easy(&input),
        (3, "hard") => day_3::hard(&input),
        (4, "easy") => day_4::easy(&input),
        (4, "hard") => day_4::hard(&input),
        (5, "easy") => day_5::easy(&input),
        (5, "hard") => day_5::hard(&input),
        (day, level) => {
            eprintln!("error: no solution for day {day}, level {level}");
            process::exit(2);
        }
    };
    println!("Result is {result}");
}
