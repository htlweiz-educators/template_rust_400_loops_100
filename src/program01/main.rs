use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a final number: ");
    io::stdout().flush().expect("Failed to flush stdout");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let input: i32 = input.trim_end().parse().expect("FAiled to parse");
    println!();
    for count in 0..=input {
        print!(" {count}");
    }
    println!();
}
