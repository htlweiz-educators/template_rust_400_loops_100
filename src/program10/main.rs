use std::io::{self, Write};

fn main() {
    loop {
        let mut input = String::new();
        print!("Please enter a number bigger or equal to 100 and smaller or equal to 200: ");
        io::stdout().flush().expect("Failed to flush stdout");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let trimmed = input.trim();
        match trimmed.parse::<i32>() {
            Ok(num) => {
                if !(100..=200).contains(&num) {
                    println!("Told you inbetween 100 and 200, you fool!");
                } else {
                    println!("Great, thanks! Your input was {}.", num);
                    break;
                }
            }
            Err(_msg) => {
                println!("A-NUMBER, Not an text!");
            }
        }
    }
}
