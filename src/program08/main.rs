

fn main() {
    for i in 1..=127 {
        print!("{:03} ", i);
        if (32..=126).contains(&i) {
            print!("{}", i as u8 as char);
        }
        println!();
    }
}
