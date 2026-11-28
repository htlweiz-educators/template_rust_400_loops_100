use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a final number: ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let trimmed = input.trim();
    println!();
    if let Ok(num) = trimmed.parse::<i32>() {
        if num < 0 {
            println!("Only positive numbers!");
        } else {
            let mut results = Vec::new();
            for i in 0..=num {
                results.push(i.to_string());
            }
            println!("{}", results.join(", "));
        }
    }
}
