use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a number: ");
    io::stdout().flush().expect("Failed to flush stdout");
    io::stdin().read_line(&mut input).expect("Failed to read line");
    
    let trimmed = input.trim();
    if let Ok(num) = trimmed.parse::<i32>() {
        println!();
        let mut sum = 0;
        let mut temp_num = num.abs();
        while temp_num > 0 {
            sum += temp_num % 10;
            temp_num /= 10;
        }
        println!("The digit sum is {}.", sum);
    }
}
