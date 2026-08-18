use rand::RngExt;
use std::io;
fn main(){
    let mut rng = rand::rng();
    let secret_number = rng.random_range(1..=100);
    let mut count = 0;
    loop{
        if count < 3 {
            let mut input = String::new();
            println!("Enter your guess:");
            io::stdin().read_line(&mut input).unwrap();
            let guess : i32= input.trim().parse().unwrap();
            if guess == secret_number {
                println!("Correct!");
                break;
            } else {
                if guess > secret_number {
                    println!("Too high");
                } else if guess < secret_number {
                    println!("Too low");
                }
                count += 1;
            }
        } else {
            println!("You lost!");
            break;
        }
    }
}