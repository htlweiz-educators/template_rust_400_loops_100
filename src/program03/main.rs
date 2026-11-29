use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    print!("Please enter a final number: ");
    io::stdout().flush().unwrap();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let input: i32 = input.trim_end().parse().expect("Failed to parse");
    let mult = match input < 0 {
        true => -1,
        _ => 1,
    };
    println!();
    for count in 0..=(input * mult) {
        if count == (input * mult) {
            println!("{}", count * mult)
        } else {
            print!("{}, ", count * mult);
        }
    }
}
