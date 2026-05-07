#![allow(unused)]

use std::str::FromStr;

fn prompt(message: &str) -> String {
    println!("{}", message);

    let mut input = String::new();

    std::io::stdin()
        .read_line(&mut input)
        .expect("read line from stdin");

    input.trim().to_string()
}

fn prompt_usize(message: &str) -> usize {
    loop {
        let answer = prompt(message);

        let answer: Result<usize, _> = answer.parse();

        if let Ok(answer) = answer {
            return answer;
        }

        println!("Please enter a number equal to or greater than 0.");
    }
}

fn prompt_percentage(message: &str) -> u8 {
    loop {
        let answer = prompt(message);

        let answer: Result<u8, _> = answer.parse();

        match answer {
            Ok(answer) if answer <= 100 => {
                return answer
            }
            _ => {
                println!("Please enter a number between 0 and 100.");
            }
        }
    }
}

pub struct Prompt;

impl Prompt {
    pub fn bet(available_funds: usize) -> usize {
        prompt_usize("Place your bet")
    }
    pub fn pause() {
        prompt("press [enter] to continue");
    }
    pub fn high_card() -> u8 {
        prompt_percentage("High Card")
    }
    pub fn pair() -> u8 {
        prompt_percentage("Pair")
    }
    pub fn two_pair() -> u8 {
        prompt_percentage("Two Pair")
    }
    pub fn three_of_a_kind() -> u8 {
        prompt_percentage("Three of a Kind")
    }
    pub fn straight() -> u8 {
        prompt_percentage("Straight")
    }
    pub fn flush() -> u8 {
        prompt_percentage("Flush")
    }
    pub fn full_house() -> u8 {
        prompt_percentage("Full House")
    }
    pub fn four_of_a_kind() -> u8 {
        prompt_percentage("Four of a Kind")
    }
    pub fn straight_flush() -> u8 {
        prompt_percentage("Straight Flush")
    }
    pub fn royal_flush() -> u8 {
        prompt_percentage("Royal Flush")
    }
}
