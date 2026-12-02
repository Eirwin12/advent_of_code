use std::fs;

pub fn get_input(path: &str) -> Vec<u32> {
    let content = fs::read_to_string(path).expect("file does not exist");
    let mut vector = Vec::new();
    for lines in content.lines() {
        vector.push(lines.parse().expect("this should be a number"));
    }
    vector
}

pub fn taak1(input: &str) -> u32{
    //pad is het patroon roygbv, roygbv,  etc...
    //acter elkaar is: roygbvroygbv...
    //de lange sequence kan gesimuleerd worden door patroon 2 keer repeteren
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v','r', 'o', 'y', 'g', 'b', 'v'];
    //start op 'r' en we gaan naar de volgende letter van de input. start is toevallig ook eerste letter van de vector
    let mut huidige_positie = 0;
    let mut afstand: u32 = 0;
    for char in input.chars(){
        for i in huidige_positie+1..pattern.len() {
            if pattern[i] == char {
                let gelopen_afstand = u32::try_from(i - huidige_positie).ok();
                match gelopen_afstand {
                    Some(v) => afstand += v,
                    None => (), 
                }
                if i >= pattern.len()/2 {
                    huidige_positie = i-6;
                }
                else {
                    huidige_positie = i;
                }
            }
        }
    }
    afstand
}

// pub fn taak2(input: &Vec<u32>, aantaldingen: usize) -> Vec<u32> {
//     let mut output: Vec<(u32, u32)> = vec![(0, u32::MAX);aantaldingen];
//     let mut id: HashMap<&u32,u32> = HashMap::new();
//     for number in input {
//         let count = id.entry(number).or_insert(0);
//         *count += 1;
//     }
//     let mut index = 0;
//     for id in &id {
//         //index wijst altijd naar de kleinste waarde dat nu opgeslagen is. 
//         if *id.1 < output[index].1 {
//             output[index].0 = **id.0;
//             output[index].1 = *id.1;
//             for i in 0..3 {
//                 if output[i].1 > output[index].1 {
//                     index = i;
//                 }
//             }
//         }
//     }
//     // println!("{:?}", &id);
//     // println!("{:?}", &output);
//     return vec![output[0].0, output[1].0, output[2].0];
// }

#[cfg(test)]
mod tests {
    use std::{assert_eq, println};

use super::*;

    // #[test]
    // fn test_read_txt() {
    //     let output = get_input("../testInputDay2.txt");//een aanmaken
    //     let verwachte_output = [57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76];
    //     for i in 0..verwachte_output.len() {
    //         assert_eq!(output[i], verwachte_output[i]);
    //     }
    // }

    #[test]
    fn test_uitgelegde_voorbeeld() {
        let input = "obbvb";
        let verwachte_output: u32 = 16;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_1() {
        let input = "roygbv";
        let verwachte_output: u32 = 11;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_2() {
        let input = "vbgyor";
        let verwachte_output: u32 = 30;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_3() {
        let input = "vvvvvv";
        let verwachte_output: u32 = 35;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    // #[test]
    // fn test_taak2() {
    //     let input =vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43,43, 76];
    //     let verwachte_output = [45, 78, 55];
    //     let output = taak2(&input, 3);
    //     println!("{:?}", output);
    //     for verwachte_output in verwachte_output{
    //         assert!(output.contains(&verwachte_output));
    //     }
    //     //hetzelfde functie als de eerste taak. hertesten just to be sure. 
    //     let input = multiply_list(&output);
    //     assert_eq!(input, 193050);
    // }
}
