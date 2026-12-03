use std::fs;

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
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
                // println!("character is: {char}, positie is: {}", pattern[huidige_positie]);
                // println!("afstand: {afstand}");
                break;
            }
        }
    }
    afstand
}

use std::collections::HashMap;
//splits taak2 in twee delen: rearange de string en dan calc de route (taak1)
pub fn taak2(input: &str) -> String {
    //patroon moet op de inverse volgorde gevolgd worden, maar 'r' moet wel als eerst. 
    //'r' is de start, dus natuurlijk eerst 'r' checken. 
    //om nu lengte 5 (en dan 6) te krijgen, moet de vorige letter gebruikt worden (dit geval 'v').
    let reverse_pattern_r_first = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut chars = HashMap::new();
    //tel hoe veel letters aanwezig is. na alles getelt, maken we de nieuwe string (als vector?)
    for char in input.chars() {
        let count = chars.entry(char).or_insert(0);
        *count += 1;
    }
    let mut string: Vec<char> = Vec::new();
    for character in reverse_pattern_r_first {
        if !chars.contains_key(&character) {
            continue;
        }
        //nu zeker dat het char in de string zat
        string.extend(vec![character; *chars.get(&character).unwrap()]);
    }
    // println!("{:?}", string);
    string.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_read_txt() {
        let output = get_input("../testInputDay2.txt");//een aanmaken
        assert_eq!(output, "vvvvvv");
        //dit is eerder getest, maar test het wel nogmaals
        let output = taak1(&output);
        assert_eq!(output, 35);
    }

    #[test]
    fn test_uitgelegde_voorbeeld_t1() {
        let input = "obbvb";
        let verwachte_output: u32 = 16;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_1_t1() {
        let input = "roygbv";
        let verwachte_output: u32 = 11;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_2_t1() {
        let input = "vbgyor";
        let verwachte_output: u32 = 30;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_3_t1() {
        let input = "vvvvvv";
        let verwachte_output: u32 = 35;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }

    #[test]
    fn test_uitgelegde_voorbeeld_t2() {
        let input = "rybryb";
        let verwachte_output = "rrbbyy";
        let output = taak2(&input);
        assert_eq!(output, verwachte_output);
        let verwachte_output = 32;
        let output = taak1(&output);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_1_t2 () {
        let input = "vrvbvg";
        let verwachte_output = "rvvvbg";
        let output = taak2(&input);
        assert_eq!(output, verwachte_output);
        let verwachte_output = 33;
        let output = taak1(&output);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_2_t2() {
        let input = "groovyyoyo";
        let verwachte_output: u32 = 55;
        let output = taak1(&taak2(input));
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_uitgelegde_3_t2() {
        let input = "roygbvroygbvroygbv";
        let verwachte_output: u32 = 103;
        let output = taak1(&taak2(input));
        assert_eq!(output, verwachte_output);
    }
}
