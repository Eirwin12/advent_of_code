use std::{fs, println};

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

fn vind_hashtag(input: &Vec<&str>, rij: usize, index: usize) -> Option<bool> {
    let mut temp_index = 0;
    for character in input[rij].chars() {
        if temp_index != index {
            temp_index += 1;
            continue;
        }
        if character == '#' {
            return Some(true);
        }
        else {
            return Some(false);
        }
    }
    None
}
use std::collections::HashSet;
fn tweede_hashtag_vinden(input: &Vec<&str>, rij_number_eerste_hashtag: usize, index_eerste_hashtag: usize) -> Option<u32> {
    // println!("hoek1 is op punt: ({rij_number_eerste_hashtag}, {index_eerste_hashtag})");
    let mut bekeken_punten: HashSet<(usize, usize)> = HashSet::new();
    let mut aantal_vierkanten = 0;
    for rij_number in rij_number_eerste_hashtag..(input.len()) {
        let start_index = if rij_number ==rij_number_eerste_hashtag {index_eerste_hashtag} else {0};
        let mut index = 0;
        for char in input[rij_number].chars() {
            // println!("char: {char} and char == '#' {}", char == '#');
            if (start_index != 0 && index <=start_index) || (index == index_eerste_hashtag) {
                // println!("(start_index != 0 && index <=start_index|| (index == index_eerste_hashtag)) geeft: {}", (start_index != 0 && index <=start_index) || (index == index_eerste_hashtag));
                // println!("start_index: {start_index}, index: {index}, : index_eerste_hashtag: {index_eerste_hashtag}");
                //index is nu eerder dan het eerste hashtag. alles ervoor is gecheckt, dus kan geskipt worden. 
                index += 1;
                continue;
            }
            // println!("kom ik hier???");
            if char == '#' {
                // println!("hoek2 is op punt: ({rij_number}, {index})");
                //kijk of we deze punt al hebben bekekn of niet. 
                if bekeken_punten.contains(&(rij_number, index)) {
                    index += 1;
                    continue;
                }
                //we hebben een '#' gevonden!!
                //bereken de twee andere punten. de vierkant kan alleen op 1 manier gemaakt worden met deze twee punten!
                //de tweede manier kan niet, omdat alle punten erboven al bekeken zijn. 
                let mut lengte_index = i32::try_from(index).ok().unwrap() - i32::try_from(index_eerste_hashtag).ok().unwrap();
                let mut lengte_rij = i32::try_from(rij_number).ok().unwrap() - i32::try_from(rij_number_eerste_hashtag).ok().unwrap();
                //2 hoeken gevonden, dus we moeten nog twee vinden
                //range van 2 tot 4 == 0 tot 2, maar dit maakt (voor mij) duidelijk dat de laatste twee gevonden nog moet worden
                let mut volgende_index = i32::try_from(index_eerste_hashtag).ok().unwrap(); 
                let mut volgende_rij = i32::try_from(rij_number_eerste_hashtag).ok().unwrap();
                for i in 3..=4 {
                    // println!("lengte_index: {lengte_index}, lengte_rij: {lengte_rij}");
                    //als lengte positief is, moet de derde punt (een na laagste punt) links zitten. 
                    //als lengte negatief is, moet de vierde punt rechts zitten. 
                    volgende_index = if lengte_index <= 0 {i32::try_from(volgende_index).ok().unwrap() + lengte_rij} else {i32::try_from(volgende_index).ok().unwrap() - lengte_rij};
                    //                                                              getal1 - (- getal2) = getal1 + getal2
                    volgende_rij = if lengte_index <= 0 {i32::try_from(volgende_rij).ok().unwrap() - lengte_index} else {i32::try_from(volgende_rij).ok().unwrap() + lengte_index};
                    // println!("hoek{i} is op punt: ({volgende_rij}, {volgende_index})");
                    //de punt moet wel binnen de grid zitten
                    if  volgende_index<0 || volgende_rij as usize >= input.len() || volgende_index < 0 || volgende_index as usize >= input[volgende_rij as usize].chars().count() {
                        break;
                    }
                    //vanuit het eerste punt, de derde punt zal wijzen naar punt twee, dus als we deze punt vinden, skip zodat punten niet dubbel getelt worden
                    if i == 3 && !bekeken_punten.insert((volgende_rij as usize, volgende_index as usize)) {
                        break;
                    }
                    //als de '#' niet gevonden wordt, kunnen we geen vierkant maken. 
                    if vind_hashtag(input, volgende_rij as usize, volgende_index as usize) != Some(true) {
                        if i>= 4 {
                            //we moeten de vorige toegevoegde waarde wel weer eruit halen (alleen bewaren als het een vierkant vormt)
                            //gelukkig kunnen we de vorige punten terugrekenen, is de omgekeerde operaties als de eerdere code. 
                            volgende_index = if lengte_index <= 0 {i32::try_from(volgende_index).ok().unwrap() - lengte_rij} else {i32::try_from(volgende_index).ok().unwrap() + lengte_rij};
                            //                                                              getal1 - (- getal2) = getal1 + getal2
                            volgende_rij = if lengte_index <= 0 {i32::try_from(volgende_rij).ok().unwrap() + lengte_index} else {i32::try_from(volgende_rij).ok().unwrap() - lengte_index};
                            bekeken_punten.remove(&(volgende_rij as usize, volgende_index as usize));
                        }
                        break;
                    }
                    //als we een hashtag hebben gevonden EN we zijn bij de laatste iteratie (3), dan hebben we een vierkant gevonden!
                    if  i >= 4 {
                        aantal_vierkanten+= 1;
                    }
                    //voorbereiden voor volgende iteratie...

                    //als we een negatief lengte_index hebben (derde punt zit aan de linker kant), dan moet de volgende actie naar rechts gaan. 
                    //als we een positief lengte_index hebben (derde punt zit aan de rechter kant), dan moet de volgende actie naar links gaan. 
                    //conclusie, volgende iteratie moet de tegen overgestelde actie doen 
                    
                    //naar links is de positieve case. lengte_index moet positief zijn en we moeten (origineel) lengte_index stappen links (aftellen). 
                    //  omlaag is positief (vector verder gaan), en we moeten (origineel) lengte_rij omlaag (optellen)
                    //als normaal switchen: lengte_rij wordt lengte_index (is negatief) en lengte_index wordt lengte_rij(wordt positief). 
                    //logica boven kijken... volgende_index - (pos) lengte_index is aftellen. volgende_rij + (neg) lengte_rij is aftellen. dus lengte_rij moeten we nog positief maken!!

                    //rechts is de negatieve case. lengte_index moet negatief zijn en we moeten (origineel) lengte_index stappen rechts (optellen, want vector)
                    //  omlaag is positief (vector verder gaan), en we moeten (origineel) lengte_rij omlaag (optellen)
                    //als normaal switchen: lengte_rij wordt lengte_index (is positief) en lengte_index wordt lengte_rij(wordt positief) --> maak voor dit conversie lengte_rij al negatief!!
                    //logica boven kijken(met verandering) volgende_index - (neg) lengte_index is optellen. volgende_rij + (pos) volgende_rij is optellen. dus lengte_index negatief maken!!
                    let temp = lengte_index;
                    lengte_index = if temp <0 {lengte_rij} else {-1*lengte_rij};
                    lengte_rij = if temp <0 {-1*temp} else {temp};
                    //als lengte index pos: lengte_rij == lengte_index en moet de beweging moet naar boven (negatief)) en lengte index == lengte_rij en moet links gaan (negatief)
                    //met huidige logica, nieuwe lengte_index moet negatief worden. dan wordt nieuwe lengte_index +- lengte_rij en 

                }
            }
            index += 1;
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
                if let Some(vierkanten) = tweede_hashtag_vinden(input, rij_number, index){
                    aantal_vierkanten += vierkanten;
                    // println!("vierkant count: {aantal_vierkanten}");
                }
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

    #[test]
    fn test_1_vierkant_t2() {
        let input = ["#...#\n.....\n.....\n.....\n#...#", 
                                ".#...\n....#\n.....\n#....\n...#.",
                                "..#..\n.....\n#...#\n.....\n..#...",
                                "....#..\n.......\n#......\n.......\n......#\n.......\n..#...."];
        let verwachte_output: u32 = 1;
        for i in 0..input.len() {
            println!("grid bekijken:\n{}", input[i]);
            let mut input_vector = Vec::new();
            for j in input[i].lines() {
                input_vector.push(j);
            }
            let output = taak2(&input_vector);
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_6_vierkant_t2() {
        let input = ["#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#", 
                                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."];
        let verwachte_output: u32 = 6;
        for i in 0..input.len() {
            println!("grid bekijken:\n{}", input[i]);
            let mut input_vector = Vec::new();
            for j in input[i].lines() {
                input_vector.push(j);
            }
            let output = taak2(&input_vector);
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_5_vierkant_t2() {
        let input = ["#.###\n.##.#\n##.##\n.#.#.\n.##.#"];
        let verwachte_output: u32 = 5;
        for i in 0..input.len() {
            println!("grid bekijken:\n{}", input[i]);
            let mut input_vector = Vec::new();
            for j in input[i].lines() {
                input_vector.push(j);
            }
            let output = taak2(&input_vector);
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_196_vierkant_t2() {
        let input = ["#######\n#######\n#######\n#######\n#######\n#######\n#######"];
        let verwachte_output: u32 = 196;
        for i in 0..input.len() {
            println!("grid bekijken:\n{}", input[i]);
            let mut input_vector = Vec::new();
            for j in input[i].lines() {
                input_vector.push(j);
            }
            let output = taak2(&input_vector);
            assert_eq!(output, verwachte_output);
        }
    }
}
