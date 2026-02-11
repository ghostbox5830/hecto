use rand::Rng;
use rand::seq::IndexedRandom;
use rand::seq::SliceRandom;
use rand::thread_rng;
fn main() {
    println!(
        "Welcome to the secure password generator! \n \nA helpful tool to create random passwords, with no two results the same. (Have your notebooks handy!) \n
        \nThe standard secure password is typically a minimum of 12 characters long, with uppercase and lowercase letters, symbols, and numbers.\n"
    );

    /*let lowercase = vec![
            "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r",
            "s", "t", "u", "v", "w", "x", "y", "z",
        ];

        let uppercase = vec![
            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R",
            "S", "T", "U", "V", "W", "X", "Y", "Z",
        ];
        let number: Vec<&str> = vec!["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
        let symbols = vec!["!", "@", "#", "$", "&", "*", "?"];
    */
    let characterBank = vec![
        'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r',
        's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J',
        'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '1', '2',
        '3', '4', '5', '6', '7', '8', '9', '0', '!', '@', '#', '$', '&', '*', '?',
    ];
    /* let mut combined_vec = Vec::new();
    combined_vec.extend(lowercase);
    combined_vec.extend(uppercase);
    combined_vec.extend(number);
    combined_vec.extend(symbols);*/

    let count_to_pick = 12;
    let mut rng = thread_rng();
    let selected_items: String = characterBank
        .choose_multiple(&mut rng, count_to_pick)
        .collect();
    println!("New Password: {:?}\n", selected_items);

    // println!("{:?}", combined_vec);
    /*

    let mut rng = rand::thread_rng();

    let index1 = rng.gen_range(0..lowercase.len());
    let index2 = rng.gen_range(0..uppercase.len());
    let index3 = rng.gen_range(0..number.len());
    let index4 = rng.gen_range(0..symbols.len());

    let item1 = lowercase[index1];
    let item2 = uppercase[index2];
    let item3 = number[index3];
    let item4 = symbols[index4];

    println!("Random item from arr1:{}", item1);
    println!("Random item from arr2:{}", item2);
    println!("Random item from arr3:{}", item3);
    println!("Random item from arr4:{}", item4);
    */

    /*let selected_items: Vec<&i32> = number.choose_multiple(&mut rng, count_to_pick).collect();

    println!("Selected items: {:?}", selected_items);

    match number.choose(&mut rand::rng()) {
        Some(i) => println!("{} {}", i, i),
        None => todo!(),
    }*/
}
