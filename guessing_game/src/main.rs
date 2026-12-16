use std::io;
use std::cmp::Ordering;
use rand::prelude::*;

fn main() {
    let secret_number = rand::rng().random_range(1..=100);

    loop {
        let mut guess = String::new();

        println!("Please input your guess ");

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read input");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please Enter valide Number");
                continue;
            }
        };

        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("You Won!");
                break;
            }
            Ordering::Greater => println!("Number is too big"),
            Ordering::Less => println!("Number is too small"),
        }
    }
}
