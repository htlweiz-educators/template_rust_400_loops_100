use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a number: ");
    io::stdout().flush().expect("Failed to flush stdout");
    io::stdin().read_line(&mut input).expect("Failed to read line");
    
    let trimmed = input.trim();
    if let Ok(num) = trimmed.parse::<i32>() {
        println!();
        let is_prime = if num <= 1 {
            false
        } else {
            let mut prime = true;
            for i in 2..num {
                if num % i == 0 {
                    prime = false;
                    break;
                }
            }
            prime
        };

        if is_prime {
            println!("{} is prime.", num);
        } else {
            println!("{} is not prime.", num);
        }
    }
}
