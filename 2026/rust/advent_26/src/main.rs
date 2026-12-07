// use crate::day1::get_input;

mod day7;
// mod day3;
// use crate::day1::{get_input, taak2, multiply_list};

fn main() {
    use std::time::Instant;
    // let content = day4::get_input("../inputDay4.txt");
    // let input = day4::  input_to_string(&content);
    let mut input = day5::Dag5 {input: day5::get_input("../inputDay5.txt"), start_nummer: 0, instructies: Vec::new()};
    // let input = day3::get_input("../inputDay3.txt");
    // let input = day3::input_to_vector(&input);
    let antwoord: u32;
    input.vul_instructies();
    let now = Instant::now();
    {
        antwoord = input.taak2(4);
        // println!("{antwoord}");
    }
    // input.vul_instructies();
    // let output = input.taak2(4);
    let elapsed = now.elapsed();
    println!("output: {antwoord}\ntijd dat nodig was voor deze functie: {:.2?}", elapsed);
    // println!("niks werkt nog!");
}
