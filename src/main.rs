mod game;

use colored::Colorize;
use game::{LetterFeedback, evaluate_guess, get_target_word, validate_guess};
use std::io;

fn main() {
    let target_word = get_target_word();

    for i in 0..6 {
        let guess = get_guess(i + 1);
        let guess_evaluation = evaluate_guess(&guess, target_word);
        let mut correct = 0;

        for (ch, feedback) in guess.chars().zip(guess_evaluation) {
            match feedback {
                LetterFeedback::Correct => {
                    print!("{}", ch.to_string().green());
                    correct += 1;
                }
                LetterFeedback::Present => print!("{}", ch.to_string().yellow()),
                LetterFeedback::Absent => print!("{}", ch),
            }
        }

        let res = match correct {
            5 => "correct",
            0..5 => "incorrect",
            _ => unreachable!("Only 5 letters exist"),
        };

        println!();
        println!("Your guess was : {}", res);
        if correct == 5 {
            break;
        }
    }
    println!("Target word was : {}", target_word);
}

fn get_guess(index: u8) -> String {
    let suffix = match index {
        1 => "st",
        2 => "nd",
        3 => "rd",
        4..=6 => "th",
        _ => unreachable!("Only 6 guesses are allowed"),
    };

    loop {
        println!("Enter your {}{} guess", index, suffix);

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line!");

        match validate_guess(&guess) {
            Ok(valid_guess) => return valid_guess,
            Err(err_msg) => println!("Invalid guess : {err_msg}"),
        }
    }
}
