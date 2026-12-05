// use crate::day1::get_input;

mod day4;
// use crate::day1::{get_input, taak2, multiply_list};

fn main() {
    use std::time::Instant;
    let content = day4::get_input("../inputDay4.txt");
    let input = day4::  input_to_string(&content);
    let now = Instant::now();
    {
        // let output = day4::taak2(&input);
        // match output {
        //     Some(v) =>{println!("{v}")},
        //     _ => {println!("er gaat nog iets fout!!")},
        // }
        let output = day4::strings_overlappen(&input);
        println!("{output}");
    }
    let elapsed = now.elapsed();
    println!("tijd dat nodig was voor deze functie: {:.2?}", elapsed);
    // println!("niks werkt nog!");
}
