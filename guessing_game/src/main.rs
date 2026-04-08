
use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    println!("Guess the number!");
    let secret_number = rand::thread_rng().gen_range(1..101);
    // println!("The secret number is : {}", secret_number);

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        /*
        Rustではguessの前の値を新しい値で覆い隠す（shadowする）ことが許されているので、
        前で文字列だと定義した変数をint(u32)として再利用できる
        シャドーイング（shadowing）は、guess_strとguessのような重複しない変数を二つ作る代わりに、
        guessという変数名を再利用させてくれる
        */
        // let guess: u32 = guess.trim().parse()
        //                     .expect("Please type a number!");
        //
        // 文字列を数値に変換できなかったらcontinue
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        }
    }
}
/*

*/