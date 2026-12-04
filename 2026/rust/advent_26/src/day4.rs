use std::fs;

pub fn get_input(path: &str) -> String {
    let content = fs::read_to_string(path).expect("file does not exist");
    content.lines().collect()
}

fn sequence_herproduceren(originele_sequence: &Vec<(char, u32)>, test_sequence: &Vec<char>) -> bool {
    //makkelijkste case is originele sequence alleen maar 1 char (en x lang)
    if originele_sequence.len() == 1 {
        //als de vraag maar sequence nu al langer is dan 1, dan is er ergens iets mis gegaan. 
        if test_sequence.len() > 1 {
            return false;
        }
        if originele_sequence[0].0 == '?' {
            //als text corrupt is, boeit het niet echt wat hier komt. 
            return false;
        }
        if originele_sequence[0].0 != test_sequence[0] {
            return false;
        }
        return true;
    }
    let mut nieuw_sequence: Vec<char> = Vec::new();
    let mut lengte = 0;
    for (_, grootte) in originele_sequence {
        lengte += grootte;
        while nieuw_sequence.len() <usize::from(lengte) {
            nieuw_sequence.extend(test_sequence);
        }
    }
    //kijk nu of de sequence klopt of niet. 
    let mut index = 0;
    for characters in originele_sequence {
        if characters.0 == '?' {
            //skip deze character
            index += characters.1;
            continue;
        }
        for i in 0..characters.1 {
            if characters.0 != nieuw_sequence[index] {
                return false;
            }
            index += 1;
        }
    }
    //als het goed is, is de hele sequence nu gecheckt (nieuwe sequence kan te lang zijn, maar dat is niet erg)
    true
}

fn maak_en_test_sequence_recursief(sequence: &Vec<(char, u32)>, mut test_sequence: &Vec<char>, index_vraagtekens: &[(usize, usize)], mut bekeken_index: &Vec<usize>) -> Option<Vec<char>> {
    let acceptabele_inputs = ['r', 'o', 'y', 'g', 'b', 'v'];
    if index_vraagtekens.len() == 1 {
        for charachter in acceptabele_inputs {
            test_sequence[index_vraagtekens[0]] = charachter;
            if sequence_herproduceren(sequence, test_sequence) {
                return Some(*test_sequence);
            }
        }
        return None;
    }
    //de laatste waarde dat gevonden kan worden, is waar nu gekeken wordt in de vector index_vraagtekens. 
    let index = bekeken_index.last().unwrap();
    //alles voor en alles 
    for charachters in acceptabele_inputs {
        test_sequence[index_vraagtekens[0]] = charachters;
        let uitkomst = maak_en_test_sequence_recursief(sequence, test_sequence, &index_vraagtekens[1..], bekeken_index);
        match uitkomst {
            Some(waarde) => {return Some(waarde)},
            _ => (),
        }
    }
    None
}
//acceptabele inputs zijn: r, o, y, g, b, v
use std::collections::HashMap;
fn kortste_sequence(sequence: Vec<(char, u32)>) ->Vec<char> {
    let mut output = Vec::new();
    if sequence.len() == 1 {
        if sequence[0].0 == '?' {
            output.push('v');
        }
        else {
            output.push(sequence[0].0);
        }
        return output;
    }
    //een 'naive' aanpak: kopiëer het eerste.
    //als het eerste een '?'is, dan kopiëren we de tweede (sequence is kan dus 'rr' zijn). anders is het de eerste letter dat we zien. 
    //we nemen dan aan dat het klopt en check de sequence. als dit niet werkt, veranderen we de '?' letters tot het wel werkt. 
    //als we door alles heen zijn gegaan, dan gaan we pas naar het volgende letter(s)
    let acceptabele_inputs = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut index = 0;
    //eerst voor plek in nieuw sequence, dan plek in acceptabele inputs.
    let index_vraagtekens: Vec<(usize, usize)> = Vec::new();
    for characters in sequence {
        for _ in characters.1 {
            if characters.0 != '?' {
                for _ in 0..characters.1 {
                    output.push(characters.0);
                }
                if sequence_herproduceren(&sequence, output) {
                    return output;
                }
                index += characters.1;
                continue;
            }
            index_vraagtekens.push((index, 0));
            output.push(acceptabele_inputs[0]);

            let bekeken_index: Vec<usize> = Vec::new();
            maak_en_test_sequence_recursief(&sequence, &output, &index_vraagtekens, &bekeken_index); //sla het output op. Als dit al goed is, kunnen we door!!

            index += 1;
        }
    }
    output
}
pub fn taak1(input: &[&str]) -> u32 {
    //vector met ten minste de lengte van input
    let mut sequence: Vec<(char, u32)> = Vec::new();
    sequence.reserve(input.len());
    for tekst in input {
        for character in tekst.chars() {
            let laatste_character = if let Some(waarde) = sequence.last() {waarde} else {&(character, 0)};
            if laatste_character.0 == character {
                laatste_character.1 += 1;
                sequence.pop();
                sequence.push(*laatste_character);
            }
            else {
                sequence.push((character, 1));
            }
        }
        //ok, nu heb ik een vector van de losse charakters en hoe veel van elke karakter achter elkaar aanwezig is. 
        //alg bedenken dat nu zoekt naar het kortste sequence
    }

    let mut output_sequence = Vec::new();
    let mut output = 0;
    for i in output_sequence {
        output += i;
    }
    output
}
#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_read_txt() {
        let output = get_input("../testInputDay4.txt");//een aanmaken
        assert_eq!(output, "vvvvvv");
        //dit is eerder getest, maar test het wel nogmaals
        let output = taak1(&output);
        assert_eq!(output, 35);
    }

    #[test]
    fn test_lijn1() {
        let input = ["rgbrgbrgbr"];
        let verwachte_output = 3;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_lijn2() {
        let input = ["?rv"];
        let verwachte_output = 2;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_lijn3() {
        let input = ["o??v???y"];
        let verwachte_output = 5;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_lijn4() {
        let input = ["??bg?v??"];
        let verwachte_output = 4;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }

    #[test]
    fn test_lijn5() {
        let input = ["??b?????"];
        let verwachte_sequence = "rgb";
        let verwachte_output = 1;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_lijn6 () {
        let input = ["???"];
        let verwachte_output = 1;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld() {
        let input = ["rgbrgbrgbr", "?rv", "o??v???y", "??bg?v??", "??b?????", "???"];
        //sequence maakt in principe niet uit, als het maar het kortste code is
        let verwachte_output = 16;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
}
