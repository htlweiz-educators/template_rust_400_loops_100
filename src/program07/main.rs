use std::io::{self, Write};

fn main() {
    loop {
        let mut input1 = String::new();
        print!("Please enter the first number:  ");
        io::stdout().flush().expect("Failed to flush stdout");
        io::stdin()
            .read_line(&mut input1)
            .expect("Failed to read line");
        let num1: f64 = input1.trim().parse().unwrap_or(0.0);

        let mut input2 = String::new();
        print!("Please enter the second number: ");
        io::stdout().flush().expect("Failed to flush stdout");
        io::stdin()
            .read_line(&mut input2)
            .expect("Failed to read line");
        let num2: f64 = input2.trim().parse().unwrap_or(0.0);

        println!("---------");
        let mean = (num1 + num2) / 2.0;
        println!("Mean: {:.1}", mean);
        println!("----------------------------------------");

        if num1 == 0.0 && num2 == 0.0 {
            break;
        }
    }
}
