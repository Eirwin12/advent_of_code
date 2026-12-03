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
    //println!("{} - 1", input.len());
    for i in 0..(input.len()-1) {
        let mut index_hashtag = Vec::new();
        let mut index = 0;
        for character in input[i].chars() {
            if character == '#' {
                index_hashtag.push(index);
            }
            index += 1;
        }
        //ok, de vector heeft nu alle indexen waar een '#' gevonden kan worden.
        //nu door dit vector itereren tot alle combi's bekeken zijn. 
        if index_hashtag.len() <= 1 {
            continue;
        }
        //println!("gevonden indexen op lijn {i}: {:?}", index_hashtag);
        for voorwaarts_index in 0..index_hashtag.len() {
            for achteruit_index in ((voorwaarts_index+1)..index_hashtag.len()).rev() {
                let lengte = index_hashtag[achteruit_index] - index_hashtag[voorwaarts_index];
                //als lengte + i (huidige index + de tak omlaag) langer is dan de vector, geen vierkant en mag door checken. 
                if lengte + i >= input.len() {
                    continue;
                }
                index = 0;
                let mut hashtag_gezien = false;
                //println!("{achteruit_index} - {voorwaarts_index} = {lengte}");
                //println!("onderste lijn: {}", input[i + lengte]);
                for char in input[i + lengte].chars() {
                    if index == index_hashtag[voorwaarts_index] && char == '#' {
                        hashtag_gezien = true;
                    }
                    if index == index_hashtag[achteruit_index] && hashtag_gezien && char == '#' {
                        aantal_vierkanten += 1;
                        //println!("vierkant gevonden bij index {voorwaarts_index} en {achteruit_index}");
                        break;
                    }
                    index += 1;
                }
            }
        }
    }
    aantal_vierkanten
}

fn tweede_hashtag_vinden(input: &Vec<&str>, rij_number_eerste_hashtag: usize, index_eerste_hashtag: usize) -> Option<u32> {
    let mut aantal_vierkanten = 0;
    for rij_number in rij_number_eerste_hashtag..(input.len()-1) {
        let start_index = if rij_number ==rij_number_eerste_hashtag {index_eerste_hashtag} else {0};
        let mut index = 0;
        for char in input[rij_number].chars() {
            if rij_number == rij_number_eerste_hashtag && index <=start_index {
                //index is nu eerder dan hashtag. alles ervoor is gecheckt, dus kan geskipt worden. 
                index += 1;
                continue;
            }
            if char == '#' {
                //we hebben een '#' gevonden!! 
                // als de '#' direct onder zit, dan is het al gecheckt (horizontale lijn eerst, dan verticaal)
                if index == index_eerste_hashtag {
                    index += 1;
                    continue;
                }
                //bereken de twee andere punten. de vierkant kan alleen op 1 manier gemaakt worden met deze twee punten!
                //de tweede manier kan niet, omdat alle punten erboven al bekeken zijn. 
                let lengte = i32::try_from(index_eerste_hashtag).ok().unwrap() - i32::try_from(index).ok().unwrap();
                //als lengte positief is, moet de derde punt (een na laagste punt) links zitten. 
                //als lengte negatief is, moet de vierde punt rechts zitten. 
                if lengte >0 {
                    //punt zit rij number rechts en index nummer naar beneden (omgekeerde waardes als wanneer de tweede punt gevonden is).
                    //dit zoek werk repeteert zichzelf. kan hiervan geen recursieve alg maken??
                }
            }
        }
    }
    if aantal_vierkanten == 0 {
        None
    }
    else {
        Some(aantal_vierkanten)
    }
}

pub fn taak2(input: &Vec<&str>) -> u32 {
    //visualisatie van: https://www.reddit.com/r/adventofcode/comments/1yc3flh/2026_day_3_part_1_2_python_terminal_visualization/
    //hielp heel erg voor een mogelijke oplossing. 
    let mut aantal_vierkanten = 0;
    for rij_number in 0..(input.len()-1) {
        let mut index = 0;
        for char in input[rij_number].chars() {
            if char == '#' {
                iets...
            }
            index += 1;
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
        let verwachte_input:Vec<&str> = vec!["#####", "#####", "#####", "#####", "#####"];
        assert_eq!(input, verwachte_input);
        let verwachte_output: u32 = 30;
        let output = taak1(&input);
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
