use find_folder::Search;
use std::{error::Error, fs::read_to_string};

const INFO: (usize, usize, usize) = (12, 1, 1);
const DAY: usize = INFO.0;
const PART: usize = INFO.1;
const IS_TEST: bool = INFO.2 == 1;

macro_rules! dayload {
    ($($day:ident),*) => {
        $(
            mod $day;
        )*
        const DAYS: &[fn(String, bool)] = &[$( $day::main),*];
    };
}

dayload!(day1, day2, day3, day4, day5, day6, day7, day8, day9, day10, day11, day12);

pub mod helpers;

fn main() -> Result<(), Box<dyn Error>> {
    let tests = Search::ParentsThenKids(3, 3).for_folder("tests")?;
    let input = if IS_TEST {
        let input_path = tests.join(format!("day{DAY}-test.txt",));
        read_to_string(input_path)?
    } else {
        let client = reqwest::blocking::Client::new();
        client
            .get(format!("https://adventofcode.com/2026/day/{DAY}/input"))
            .header(reqwest::header::COOKIE, dotenv_codegen::dotenv!("COOKIE"))
            .send()?
            .text()?
            .trim()
            .to_string()
    };
    DAYS[DAY - 1](input, PART == 1);
    Ok(())
}
