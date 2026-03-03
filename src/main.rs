use core::num;
use rand::Rng;
use rand::seq::IndexedRandom;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::io;
fn main() {
    println!(
        "Welcome to the secure password generator! \n \nA helpful tool to create random passwords, with no two results the same. (Have your notebooks handy!) \n
        \nThe standard secure password is typically a minimum of 12 characters long, with uppercase and lowercase letters, symbols, and numbers.\nTo start, would you like to check a password's strength or generate a new one? Type [check] or [generate] \n"
    );

    match prompt_for_operation() {
        OperationChoice::Check => {
            println!(
                "\nTo start, please enter your password. The program will then check to see how strong it is, ranging from 0 (not secure) to 5 (very secure)."
            );
            let mut passwordGet = String::new();
            io::stdin()
                .read_line(&mut passwordGet)
                .expect("Failed to read line");
            let mut security = 0;

            let mut length = false;
            let mut uppercase = false;
            let mut lowercase = false;
            let mut symbols = false;
            let mut numbers = false;

            let trimmed = passwordGet.trim();
            let trimmedCount = trimmed.chars().count();
            if trimmedCount > 12 {
                security += 1;
                length = true;
            } else {
                security += 0;
                length = false;
            }

            if trimmed.contains([
                'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p',
                'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z',
            ]) {
                lowercase = true;
                security += 1;
            } else {
                lowercase = false;
                security += 0;
            }

            if trimmed.contains([
                'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P',
                'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
            ]) {
                uppercase = true;
                security += 1;
            } else {
                uppercase = false;
                security += 0;
            }

            if trimmed.contains(['1', '2', '3', '4', '5', '6', '7', '8', '9', '0']) {
                numbers = true;
                security += 1;
            } else {
                numbers = false;
                security += 0;
            }
            if trimmed.contains([
                '!', '@', '#', '$', '&', '*', '?', '>', '<', '/', '-', '_', '+', '=', '{', '}',
                '[', ']', ')', '(', '^', '%', '.', ',', '|', '~',
            ]) {
                symbols = true;
                security += 1;
            } else {
                symbols = false;
                security += 0;
            }

            if security == 5 {
                println!("Great security! This password is secure.");
            } else {
                println!("Security Level: {}\n", security)
            }
            if length == false {
                println!("Less than 12 characters.\n");
            }
            if lowercase == false {
                println!("Missing lowercase letters.\n");
            }
            if uppercase == false {
                println!("Missing uppercase letters.\n");
            }
            if numbers == false {
                println!("Missing numbers.\n");
            }
            if symbols == false {
                println!("Missing symbols.\n")
            }
        }
        OperationChoice::Generate => {
            let characterBank = vec![
                'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p',
                'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', 'D', 'E', 'F',
                'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V',
                'W', 'X', 'Y', 'Z', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '!', '@',
                '#', '$', '&', '*', '?', '>', '<', '/', '-', '_', '+', '=', '{', '}', '[', ']',
                ')', '(', '^', '%', '.', ',', '|', '~',
            ];
            let count_to_pick = 12;
            let mut rng = thread_rng();
            let selected_items: String = characterBank
                .choose_multiple(&mut rng, count_to_pick)
                .collect();
            println!("\nNew Password: {:?}\n", selected_items);
        }
    }
}
fn prompt_for_operation() -> OperationChoice {
    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        match OperationChoice::try_from(input.as_str()) {
            Ok(value) => return value,
            Err(_) => println!("\nError reading inquiry, please try again \n"),
        }
    }
}
enum OperationChoice {
    Check,
    Generate,
}
impl TryFrom<&str> for OperationChoice {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.trim() {
            "check" => Ok(OperationChoice::Check),
            "generate" => Ok(OperationChoice::Generate),
            _ => Err(()),
        }
    }
}
