use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a final number:");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let trimmed = input.trim();
    println!();
    if let Ok(num) = trimmed.parse::<i32>() {
        for i in 0..=num {
            print!(" {}", i);
        }
        println!();
    }
}
