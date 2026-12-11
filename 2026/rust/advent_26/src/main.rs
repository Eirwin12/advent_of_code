// use crate::day1::get_input;

use core::panic;

// mod day8;
mod day11;
// mod day3;
// use crate::day1::{get_input, taak2, multiply_list};

fn main() {
    use std::time::Instant;
    let input = day11::get_input("../../inputs/inputDay11.txt");
    // let input = day10::split_to_regions(&input);
    let now = Instant::now();
    {
        // let Some(antwoord) = day7::taak2(&input, "X") else {panic!("dit hoort niet te gebeuren!")};
        // let antwoord = day8::taak1("hqrnpjkg".to_string(), 1244, 16);
        let antwoord = day11::taak1(&input, 2026);
            println!("antwoord: {}", antwoord); 
        // panic!("kan voor 1 robot geen pad vinden");
        // println!("{antwoord}");
    }
    // input.vul_instructies();
    // let output = input.taak2(4);
    let elapsed = now.elapsed();
    println!("tijd dat nodig was voor deze functie: {:.2?}", elapsed);
    // println!("niks werkt nog!");
}
