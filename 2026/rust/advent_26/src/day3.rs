use std::fs;

//een vector van vectors om een 2d map te maken
pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}

pub fn input_to_vector(input: &str) -> Vec<&str> {
    let mut output = Vec::new();
    for lines in input.lines() {
        output.push(lines);
    }
    output

}

pub fn taak1(input: &Vec<&str>) -> u32{
    let mut aantal_vierkanten = 0;
    //loop door de hele vector (behalve de laatste lijn)
    //laatste lijn is niet nodig, omdat een vierkant kan niet gemaakt worden op het laatste lijn (alleen twee hoeken)
    for i in 0..input.len()-1 {
        let mut hashtag_gezien = false;
        let mut count = 0;
        let mut index = 0;
        for character in input[i].chars() {
            if character == '#' && hashtag_gezien{
                //nu checken count lagen laag of de hoeken gevonden kan worden
                //huidige index + count geeft aan waar de lagere lijn moet zijn
                let mut lower_count: usize = 0;
                println!("huidige lijn: {i}\nhuidige index: {index}\nhuidige count: {count}");
                if i+count < input.len() {
                    for lower_line_char in input[i+count].chars() {
                        if lower_count == (index - count) && lower_line_char != '#' {
                            break;
                        }
                        if lower_count == index {
                            if lower_line_char != '#' {
                                break;
                            }
                            //vierkant gevonden!
                            aantal_vierkanten += 1;
                            println!("vierkant gevonden!");
                            break;
                        }
                        lower_count +=1;
                    }
                }
                //deze '#' kan ook gebruikt worden voor het volgende vierkant.
                //alleen de count resetten. 
                count = 1;
                //pretty sure dat dit ook fout kan gaan. 
                //als meest linker # twee keer gebruikt wordt voor dezelfde vierkant, dan is dit verkeerd. 
            }
            else if character == '#' && !hashtag_gezien{
                //dit is de eerste # dat we nu hebben gezien
                hashtag_gezien = true;
                count += 1;
            }
            else if hashtag_gezien {
                //we zijn binnen de vierkant, dus nu tellen!
                count += 1;
            }
            index += 1;
            //als we buiten de vierkant zitten, dan doen we niks
        }
    }
    aantal_vierkanten
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_read_txt() {
        let content = get_input("../testInputDay3.txt");
        let input = input_to_vector(&content);
        let verwachte_input:Vec<&str> = vec!["#.#.#", ".....", "#.#.#", ".....", "#.#.#"];
        assert_eq!(input, verwachte_input);
        let verwachte_output: u32 = 5;
        let input_vector = Vec::new();
        let output = taak1(&input_vector);
        assert_eq!(output, verwachte_output);
    }

    #[test]
    fn test_1_vierkant_t1() {
        let input = ["#...#\n.....\n.....\n.....\n#...#", 
                                ".#..#\n.....\n.....\n.#..#\n.....",
                                ".....\n.....\n.##..\n.##..\n.....",
                                "#.###\n.##.#\n##.##\n.#.#.\n.##.#"];
        let verwachte_output: u32 = 1;
        for i in 0..4 {
            println!("grid bekijken:\n{}", input[i]);
            let mut input_vector = Vec::new();
            for j in input[i].lines() {
                input_vector.push(j);
            }
            let output = taak1(&input_vector);
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_2_vierkant_t1() {
        let input = ["#..#\n.##.\n.##.\n#..#",
                                "#...#\n.....\n..#.#\n.....\n#.#.#",
                                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
                                ".##..\n.##.#\n.....\n#.##.\n..##."];
        let verwachte_output: u32 = 2;
        for i in 0..4 {
            println!("grid bekijken:\n{}", input[i]);
            let mut input_vector = Vec::new();
            for j in input[i].lines() {
                input_vector.push(j);
            }
            let output = taak1(&input_vector);
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_5_vierkant_t1() {
        let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
        let verwachte_output: u32 = 5;
        let mut input_vector = Vec::new();
        println!("grid bekijken:\n{}", input);
        for j in input.lines() {
            input_vector.push(j);
        }
        let output = taak1(&input_vector);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_30_vierkant_t1() {
        let input = "#####\n#####\n#####\n#####\n#####";
        let verwachte_output: u32 = 30;
        let mut input_vector = Vec::new();
        println!("grid bekijken:\n{}", input);
        for j in input.lines() {
            input_vector.push(j);
        }
        let output = taak1(&input_vector);
        assert_eq!(output, verwachte_output);
    }
}
