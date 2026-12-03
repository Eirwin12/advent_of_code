// use crate::day1::get_input;

mod day3;
// use crate::day1::{get_input, taak2, multiply_list};

fn main() {
    let contents = day3::get_input("../inputDay2.txt");
    // let input = day3::taak2(&contents);
    let output = day3::taak1(&input);
    // let output = day1::multiply_list(&output);
    println!("{:?}", &output);
    // println!("niks werkt nog!");
}
