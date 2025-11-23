use rand::Rng;
use std::io;

fn main() {
    let random_number = rand::rng().random_range(1..=100);
    println!("Génération d'un nombre...");
    println!("C'est parti !");

    for i in 1..=10 {
        println!("Entrez un nombre: ");

        let answer: i32 = get_enter();

        clear_screen();

        if process_answer(answer, random_number) {
            println!("Trouvé en {i} essais");
            break;
        }

        println!("{} est incorrect", answer);
        println!("Il vous reste {} essais.", 10 - i);
        if i > 9 {
            println!("-> Vous avez perdu !");
        }
    }
    println!("\nMerci d'avoir joué !");
}

fn get_enter() -> i32 {
    loop {
        let mut str_answer = String::new();

        io::stdin().read_line(&mut str_answer).unwrap();

        match str_answer.trim().parse() {
            Ok(nb) => return nb,
            Err(_) => println!("Veuillez saisir un nombre"),
        }
    }
}

fn process_answer(answer: i32, random_number: i32) -> bool {
    if answer > random_number {
        println!("-> C'est plut petit");
    } else if answer < random_number {
        println!("-> C'est plus grand");
    } else {
        println!("-> Vous avez gagné !");
        return true;
    }
    false
}

fn clear_screen() -> () {
    print!("\x1B[2J\x1B[1;1H");
}
