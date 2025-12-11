use crate::Config;

pub mod day01;
pub mod day02;

pub trait Solution {
    fn run(&self, config: Config) -> std::io::Result<String>;
}
