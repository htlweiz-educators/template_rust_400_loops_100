use std::io::{self, Write};

fn main() {
    loop {
        let mut num = String::new();
        print!("Please enter a number bigger or equal to 100 and smaller or equal to 200: ");
        io::stdout().flush().expect("Failed to flush stdout");
        io::stdin()
            .read_line(&mut num)
            .expect("Failed to read line");

        let num: i32 = num.trim_end().parse().expect("Failed to parse");
        if !(100..=200).contains(&num) {
            println!("Told you inbetween 100 and 200, you fool!");
        } else {
            println!("Great, thanks! Your input was {}.", num);
            break;
        }
    }
}
