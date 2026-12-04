// use crate::day1::get_input;

mod day4;
// use crate::day1::{get_input, taak2, multiply_list};

fn main() {
    let content = day4::get_input("../inputDay4.txt");
    let input = day4::  input_to_vector(&content);
    let output = day4::taak1(&input);
    println!("{:?}", &output);
    // println!("niks werkt nog!");
}
