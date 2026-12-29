use std::cmp::Ordering;
use std::io;
use rand::Rng;


fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("The secret number is: {secret_number}");

    println!("Please input your guess.");
    //line is creating a mutable variable guess that is currently bound to a new
    //empty instance of string

    let mut guess = String::new();
    io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
    
    let guess:u32 = guess.trim().parse().expect("Please type a number");

    let a = 5;
    let b = 6;

    //:? print hidden char

    println!("You guessed: {guess:?}, a: {}, b: {}",a,b);
    match guess.cmp(&secret_number){
        Ordering::Less => println!("Too Small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!")
    }


    //.trim(), which removes whitespace from both ends, including the newline.
    println!("You guessed: {:?}, a: {}, b: {}",guess,a,b);

}
