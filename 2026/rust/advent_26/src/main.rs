// use crate::day1::get_input;

mod day2;
// use crate::day1::{get_input, taak2, multiply_list};

fn main() {
    let contents = day2::get_input("../inputDay2.txt");
    let input = day2::taak2(&contents);
    let output = day2::taak1(&input);
    // let output = day1::multiply_list(&output);
    println!("{:?}", &output);
    // println!("niks werkt nog!");
}
