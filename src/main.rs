mod day_1;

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

    match config.level.as_str() {
        "easy" => {
            match config.day {
                1 => day_1::easy(config.input.as_path()),
                _ => todo!()
            }
        },
        "hard" => {
            match config.day {
                1 => day_1::hard(config.input.as_path()),
                _ => todo!()
            }
        },
        _ => todo!()
    }

}
