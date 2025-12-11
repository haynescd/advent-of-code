use std::{env, process};

use advent_of_code::{Config, run};

pub mod days;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing args {err}");
        process::exit(1);
    });

    run(config);
}
