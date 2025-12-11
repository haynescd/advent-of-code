use std::fs;

use crate::days::Solution;

#[derive(Clone, Copy, PartialEq)]
enum UserChoice {
    ROCK,
    PAPER,
    SCISSORS,
}

enum GameScore {
    UserChoice(UserChoice),
    Win,
    Draw,
    Lose,
}

impl GameScore {
    const fn score(&self) -> u32 {
        match self {
            Self::UserChoice(choice) => match choice {
                UserChoice::ROCK => 1,
                UserChoice::SCISSORS => 2,
                UserChoice::PAPER => 3,
            },
            Self::Draw => 3,
            Self::Win => 6,
            Self::Lose => 0,
        }
    }
}

pub struct Day02;

impl Solution for Day02 {
    fn run(&self, config: crate::Config) -> std::io::Result<String> {
        let contents = fs::read_to_string(config.file_path)?;
        let total_score = predict_score(&contents);
        Ok(total_score.to_string())
    }
}

fn predict_score(strategy: &str) -> u32 {
    let mut total_score: u32 = 0;
    for line in strategy.lines() {
        if line.is_empty() {
            continue;
        }
        let round_strategy: Vec<&str> = line.split_whitespace().collect();
        total_score += calculate_score_for_round(round_strategy[0], round_strategy[1]);
    }
    total_score
}

fn calculate_score_for_round(opponent_choice: &str, user_str: &str) -> u32 {
    let opponent_choice: UserChoice = match decrypt_encryption_strategy(opponent_choice) {
        Some(opponent_choice) => opponent_choice,
        None => panic!("Opponent Choice doesn't exists"),
    };
    let user_choice: UserChoice =
        decrypt_encryption_strategy(user_str).unwrap_or_else(|| panic!("Invalid user choice"));

    let mut scores: Vec<GameScore> = Vec::new();

    scores.push(user_score(opponent_choice, user_choice));
    scores.push(GameScore::UserChoice(user_choice));

    let mut score_for_round: u32 = 0;
    for score in scores {
        score_for_round += score.score();
    }
    score_for_round
}

fn user_score(opponent_choice: UserChoice, user_choice: UserChoice) -> GameScore {
    match (opponent_choice, user_choice) {
        (a, b) if a == b => GameScore::Draw,
        (UserChoice::SCISSORS, UserChoice::ROCK)
        | (UserChoice::ROCK, UserChoice::PAPER)
        | (UserChoice::PAPER, UserChoice::SCISSORS) => GameScore::Win,
        _ => GameScore::Lose,
    }
}

const X: &'static str = "X";
const Y: &'static str = "Y";
const Z: &'static str = "Z";
const A: &'static str = "A";
const B: &'static str = "B";
const C: &'static str = "C";

fn decrypt_encryption_strategy(encrypted_choice: &str) -> Option<UserChoice> {
    match encrypted_choice {
        X => Some(UserChoice::ROCK),
        Y => Some(UserChoice::PAPER),
        Z => Some(UserChoice::SCISSORS),
        A => Some(UserChoice::ROCK),
        B => Some(UserChoice::PAPER),
        C => Some(UserChoice::SCISSORS),
        _ => None,
    }
}
