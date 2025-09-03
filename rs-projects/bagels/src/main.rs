use rand::prelude::*;
use std::io::{self, Write};

fn main() {
    print_introduction();

    let secret_number = generate_secret_number();

    for guess_count in 1..=10 {
        let mut guess = String::new();
        loop {
            prompt(guess_count);
            std::io::stdin().read_line(&mut guess).unwrap();
            guess = guess.trim().to_string();
            if guess.len() == 3 && guess.chars().all(|c| c.is_ascii_digit()) {
                break;
            }
            println!("Invalid input. Please enter a 3-digit number.");
            guess.clear();
        }

        if guess == secret_number {
            println!("You got it!");
            return;
        }

        let mut clues = Vec::new();
        for (i, c) in guess.chars().enumerate() {
            if c == secret_number.chars().nth(i).unwrap() {
                clues.push("Fermi");
            } else if secret_number.contains(c) {
                clues.push("Pico");
            }
        }

        if clues.is_empty() {
            println!("Bagels");
        } else {
            clues.sort();
            println!("{}", clues.join(" "));
        }
    }
}

pub fn print_introduction() {
    let introduction = r#"
Bagels, a deductive logic game.
By Al Sweigart al@inventwithpython.com

I am thinking of a 3-digit number. Try to guess what it is.
Here are some clues:
When I say: That means:
    Pico      One digit is correct but in the wrong position.
    Fermi     One digit is correct and in the right position.
    Bagels    No digit is correct.
I have thought up a number.
    You have 10 guesses to get it."#;
    println!("{}", introduction);
    println!();
}

pub fn generate_secret_number() -> String {
    let mut rng = rand::rng();
    (0..3)
        .map(|_| rng.random_range(b'0'..=b'9') as char)
        .collect()
}

pub fn prompt(count: i32) {
    println!("Guess #{}:", count);
    print!("> ");
    Write::flush(&mut io::stdout()).unwrap();
}