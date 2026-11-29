use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a final number: ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let input: i32 = input.trim_end().parse().expect("Failed to parse");
    if input < 0 {
        println!("Only positive number!")
    } else {
        for count in 00..=input {
            if count == input {
                println!("{count}")
            } else {
                print!("{count}, ");
            }
        }
    }
}
