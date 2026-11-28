use std::io::Write;

fn main() {
    for i in 1..=127 {
        print!("{:03} ", i);
        if i >= 32 && i <= 126 {
            print!("{}", i as u8 as char);
        }
        println!();
    }
}
