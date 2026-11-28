//! The program asks the user for an integer. It then outputs all integers from 0 up to and including the entered number in ascending order. A space is output before each number. The output ends with a line break.
use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a final number: ");
    io::stdout().flush().expect("Failed to flush stdout");
    io::stdin().read_line(&mut input).expect("Failed to read line");
    
    let trimmed = input.trim();
    if let Ok(num) = trimmed.parse::<i32>() {
        println!();
        let mut results = Vec::new();
        if num >= 0 {
            for i in 0..=num {
                results.push(i.to_string());
            }
        } else {
            let mut current = 0;
            while current >= num {
                results.push(current.to_string());
                if current == num {
                    break;
                }
                current -= 1;
            }
        }
        println!("{}", results.join(", "));
    }
}
