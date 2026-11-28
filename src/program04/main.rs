use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a final number: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    
    let trimmed = input.trim();
    if let Ok(num) = trimmed.parse::<i32>() {
        println!();
        let mut sum = 0;
        if num >= 0 {
            for i in 0..=num {
                sum += i;
            }
        } else {
            // Counting sum from 0 down to num. 
            // Example: num -2 -> 0 + (-1) + (-2) = -3.
            // This matches the sum logic: sum of integers from 0 down to num.
            let mut current = 0;
            while current >= num {
                sum += current;
                if current == num {
                    break;
                }
                current -= 1;
            }
        }
        println!("The sum of all numbers from 0 to {} is {}.", num, sum);
    }
}
