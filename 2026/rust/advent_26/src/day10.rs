use std::{fs, println};

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}

use std::collections::{VecDeque, HashMap, };


pub fn split_to_regions(input: &str) -> Vec<Vec<&str>> {
    let mut output = Vec::new();
    let mut region = Vec::new();
    for lijn in input.lines() {
        if lijn.is_empty() {
            output.push(region);
            region = Vec::new();
            continue;
        }
        region.push(lijn);
    }
    //ik neem aan dat de laatste niet goed gepusht wordt?
    output.push(region);
    output
} 

pub fn taak1(regions: &Vec<Vec<&str>>) -> Option<u64>{
    fn vind_pad(grid: &Vec<&str>, start_punt: (usize, usize)) ->Option<u32> {
        let mut nieuwe_inputs = VecDeque::new();
        nieuwe_inputs.push_back(start_punt);
        let mut bekeken_inputs: HashMap<(usize, usize), u32> = HashMap::new();
        bekeken_inputs.insert(start_punt, 0);
        while !nieuwe_inputs.is_empty() {
            // println!("de bekeken punten zijn nu {:?}", bekeken_inputs);
            let punt = nieuwe_inputs.pop_front().unwrap();
            for volgende_punten in [(punt.0-1, punt.1), (punt.0+1, punt.1), (punt.0, punt.1-1), (punt.0, punt.1+1)] {
                // println!("ben punt {:?} bekijken", volgende_punten);
                let Some(x) = grid.get(volgende_punten.0) else {continue;};
                let y_o = x.chars().skip(volgende_punten.1).take(1).collect::<Vec<char>>();
                match y_o[0] {
                    'S' => {
                        // println!("{:?}", bekeken_inputs);
                        // return Some(lengte)
                        return Some(bekeken_inputs.get(&punt).unwrap() + 1);
                    },
                    '.' => {
                        if bekeken_inputs.contains_key(&volgende_punten) {
                            continue;
                        }
                        let lengte = *bekeken_inputs.get(&punt).unwrap();
                        let count = bekeken_inputs.entry(volgende_punten).or_insert(1);
                        *count += lengte;
                        nieuwe_inputs.push_back(volgende_punten);
                    }
                    _ => continue, //invalide pad
                }
            }
        }
        None
    }
    let mut output = 1;
    for grid in regions {
        let mut som = 0;
        for (index_x, string) in grid.iter().enumerate() {//.iter().enumerate()
            for (index_y, character) in string.chars().into_iter().enumerate() {
                if character != '@' {
                    continue;
                }
                let lengte = vind_pad(grid, (index_x, index_y))?;
                // println!("de gevonden lengte: {lengte}");
                som += lengte;
                // println!("nieuwe som: {som}");
            }
        }
        output *= u64::from(som);
    }
    Some(output)
}

enum Pat {
    Boven, 
    Beneden,
    Links,
    Rechts
}

pub fn taak2(regions: &Vec<Vec<&str>>) -> Option<u64>{
    fn vind_pad(grid: &Vec<&str>, start_punt: (usize, usize)) ->Option<VecDeque<Pat>> {
        let mut nieuwe_inputs = VecDeque::new();
        nieuwe_inputs.push_back(start_punt);
        let mut bekeken_inputs: HashMap<(usize, usize), VecDeque<Pat>> = HashMap::new();
        bekeken_inputs.insert(start_punt, VecDeque::new());
        while !nieuwe_inputs.is_empty() {
            // println!("de bekeken punten zijn nu {:?}", bekeken_inputs);
            let punt = nieuwe_inputs.pop_front().unwrap();
            for volgende_punten in [(punt.0-1, punt.1, Pat::Boven), (punt.0+1, punt.1, Pat::Beneden), (punt.0, punt.1-1, Pat::Links), (punt.0, punt.1+1, Pat::Rechts)] {
                // println!("ben punt {:?} bekijken", volgende_punten);
                let Some(x) = grid.get(volgende_punten.0) else {continue;};
                let y_o = x.chars().skip(volgende_punten.1).take(1).collect::<Vec<char>>();
                match y_o[0] {
                    'S' => {
                        let pat = bekeken_inputs.get(&punt).unwrap();
                        // println!("{:?}", bekeken_inputs);
                        // return Some(lengte)
                        pat.push(volgende_punten.2);
                        return Some(*pat);
                    },
                    '.' => {
                        if bekeken_inputs.contains_key(&(volgende_punten.0, volgende_punten.1)) {
                            continue;
                        }
                        let prev_vector = *bekeken_inputs.get(&punt).unwrap();
                        let vector = bekeken_inputs.entry((volgende_punten.0, volgende_punten.1)).or_insert(prev_vector);
                        vector.push_back(volgende_punten.2);
                        nieuwe_inputs.push_back((volgende_punten.0, volgende_punten.1));
                    }
                    _ => continue, //invalide pad
                }
            }
        }
        None
    }
    let mut output = 1;
    for grid in regions {
        let mut alle_paden: Vec<VecDeque<Path>> = Vec::new();
        let mut terug_gaan: Vec<Vec<Path>> = Vec::new();
        let mut som = 0;
        for (index_x, string) in grid.iter().enumerate() {//.iter().enumerate()
            for (index_y, character) in string.chars().into_iter().enumerate() {
                if character != '@' {
                    continue;
                }
                alle_paden.push(vind_pad(grid, (index_x, index_y))?);
                terug_gaan.push(Vec::new());
                // println!("de gevonden lengte: {lengte}");
                // println!("nieuwe som: {som}");
            }
        }
        // *sighs, nu de pad terug volgen
        let mut indexs: Vec<usize> = vec![0;alle_paden.len()];
        let lengte = 0_u64;
        'big: loop {
            //als alles gelijk is, dan doen we die stap
            let output_b = true;
            for i in 1..alle_paden.len() {
                if alle_paden[i][0] != alle_paden[i][0] {
                    output_b = false;
                    break;
                }
                if output_b {
                    for deque in alle_paden {
                        deque.pop_front();
                    }
                    continue 'big;
                }
                //er is een mismatch ergens. 
                //misschien later. dit gaat echt veel code zijn, hoe langer ik dit schrijf
            }
        }
        output *= som;
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    // #[test]
    // fn test_read_txt() {
    //     let output = get_input("../testInputDay2.txt");//een aanmaken
    //     assert_eq!(output, "vvvvvv");
    //     //dit is eerder getest, maar test het wel nogmaals
    //     let output = taak1(&output);
    //     assert_eq!(output, 35);
    // }

    #[test]
    fn test_enkele_robot () {
        let input = vec!["#######
#@#...#
#.#.#.#
#...#.#
#.#####
#....S#
#######".lines().collect::<Vec<&str>>()];
        let output = taak1(&input);
        assert_eq!(output, Some(8));
        let input = vec!["#######
#@....#
#.###.#
#.#.#.#
#.#.#.#
#...#S#
#######".lines().collect::<Vec<&str>>()];
        let output= taak1(&input);
        assert_eq!(output, Some(8));
        let input = vec!["#######
#@....#
#.#####
#.#...#
#.#.#.#
#...#S#
#######".lines().collect::<Vec<&str>>()];
        let output = taak1(&input);
        assert_eq!(output, Some(12));
    }

    #[test]
    fn test_region1() {
        let input = vec!["###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
###################".lines().collect::<Vec<&str>>()];
        let output = taak1(&input);
        assert_eq!(output, Some(28));
    }

    #[test]
    fn test_region2() {
        let input = vec!["#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
".lines().collect::<Vec<&str>>()];
        let output = taak1(&input);
        assert_eq!(output, Some(36));
    }

    #[test]
    fn test_region3() {
        let input = vec!["#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################".lines().collect::<Vec<&str>>()];
        let output = taak1(&input);
        assert_eq!(output, Some(48));
    }

    fn test_alles_taak1() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        let input = split_to_regions(input);
        let mut verwachte_input: Vec<Vec<&str>> = Vec::new();
        verwachte_input.push("###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################".lines().collect::<Vec<&str>>());
        verwachte_input.push("#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################".lines().collect::<Vec<&str>>());
        verwachte_input.push("#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################".lines().collect::<Vec<&str>>());
        assert_eq!(input, verwachte_input);
        let output = taak1(&input);
        assert_eq!(output, Some(48384));
    }
}