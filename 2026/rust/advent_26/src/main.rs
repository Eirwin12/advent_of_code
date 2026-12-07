// use crate::day1::get_input;

use core::panic;

use crate::day7::{get_input, taak1};

mod day7;
// mod day3;
// use crate::day1::{get_input, taak2, multiply_list};

fn main() {
    use std::time::Instant;
    let input = get_input("../inputDay7.txt");
    let input = input.lines().collect::<Vec<&str>>();
    let now = Instant::now();
    {
        let Some(antwoord) = taak1(&input, "SHOVEL") else {panic!("dit hoort niet te gebeuren!")};
        println!("antwoord: ({}, {})", antwoord.0, antwoord.1);
        // println!("{antwoord}");
    }
    // input.vul_instructies();
    // let output = input.taak2(4);
    let elapsed = now.elapsed();
    println!("tijd dat nodig was voor deze functie: {:.2?}", elapsed);
    // println!("niks werkt nog!");
}
