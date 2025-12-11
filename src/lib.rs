use crate::days::{Solution, day01::Day01, day02::Day02};

pub mod days;

pub struct Config {
    pub file_path: String,
    pub advent_day: String,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough parameters");
        }

        let file_path = args[1].clone();
        let advent_day = args[2].clone();
        return Ok(Config {
            file_path,
            advent_day,
        });
    }
}

pub fn run(config: Config) {
    let day = match extract_advent_day(&config.advent_day) {
        Some(day) => day,
        None => panic!("Day not available"),
    };

    let output = match day.run(config) {
        Ok(output) => output,
        Err(e) => panic!("{e}"),
    };
    println!("{output}");
}

fn extract_advent_day(advent_day: &str) -> Option<Box<dyn Solution>> {
    match advent_day {
        "day01" => Some(Box::new(Day01)),
        "day02" => Some(Box::new(Day02)),
        _ => None,
    }
}
