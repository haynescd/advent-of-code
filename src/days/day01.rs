use std::{cmp::max, fs};

use crate::days::Solution;

pub struct Day01;

impl Solution for Day01 {
    fn run(&self, config: crate::Config) -> std::io::Result<String> {
        let contents = fs::read_to_string(config.file_path)?;

        let max = extract_calories_per_elf(&contents);
        Ok(max.to_string())
    }
}

fn extract_calories_per_elf(raw_calories: &str) -> u32 {
    let mut max_calories = 0;
    let mut current_calorie_sum = 0;
    for line in raw_calories.lines() {
        if line.is_empty() {
            max_calories = max(max_calories, current_calorie_sum);
            current_calorie_sum = 0;
            continue;
        }
        let calorie: u32 = line.parse().unwrap();
        current_calorie_sum += calorie;
    }
    max_calories
}
