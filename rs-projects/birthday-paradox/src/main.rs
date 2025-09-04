use std::io::Write;

use rand::Rng;

    static MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];

fn main() {
    print_introduction();

    let round = 10100;
    let mut duplicates_found = 0;
    let numbers = prompt_count();

    for _ in 0..round {
        
        let birthdays = generate_birthdays(numbers);

        if let Some(duplicate) = find_duplicates(&birthdays) {
            duplicates_found += 1;
            println!("Duplicate birthday found: {}", duplicate);
        } else {
            println!("No duplicate birthdays found.");
        }
    }
    let probability = (duplicates_found as f64 / round as f64) * 100.0;
    println!("Out of {} simulations, there were {} with duplicate birthdays.", round, duplicates_found);
    println!("That's {:.2}% probability of a shared birthday in a group of people.", probability);
}

pub fn print_introduction() {
    let introduction = r#"
Birthday Paradox Simulation, by Al Sweigart al@inventwithpython.com
Explore the surprising probabilities of the "Birthday Paradox".
More info at https://en.wikipedia.org/wiki/Birthday_problem
View this code at https://nostarch.com/big-book-small-python-projects
Tags: short, math, simulation"#;
    println!("{}", introduction);
}

pub fn find_duplicates(birthdays: &[String]) -> Option<String> {
    let mut seen = std::collections::HashSet::new();
    for birthday in birthdays {
        if !seen.insert(birthday) {
            return Some(birthday.clone());
        }
    }
    None
}

pub fn prompt_count() -> usize {
    println!("How many birthdays shall I generate? (Max 100)");
    print!("> ");
    Write::flush(&mut std::io::stdout()).unwrap();

    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let input = input.trim();
    match input.parse() {
        Ok(num) if num > 0 && num <= 100 => num,
        _ => {
            println!("Invalid input. Using 23.");
            23
        }
    }
}

pub fn generate_birthdays(count: usize) -> Vec<String> {
    let mut rng = rand::rng();
    let mut birthdays = Vec::new();

    for _ in 0..count {
        let month = MONTHS[rng.random_range(0..MONTHS.len())];
                let day = match month {
            "February" => {
                rng.random_range(1..=28)
            }
            "April" | "June" | "September" | "November" => {
                rng.random_range(1..=30)
            }
            _ => {
                rng.random_range(1..=31)
            }
        };

        let birthday = format!("{} {}", month, day);
        birthdays.push(birthday);
    }

    birthdays
}
