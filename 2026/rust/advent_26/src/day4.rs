use std::fs;

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}
pub fn input_to_vector(content: &str) ->Vec<&str> {
    content.lines().collect()
}
fn sequence_herproduceren(originele_sequence: &str, test_sequence: &Vec<char>) -> bool {
    let mut nieuw_sequence: Vec<char> = Vec::new();
    while nieuw_sequence.len() < originele_sequence.chars().count() {
        nieuw_sequence.extend(test_sequence);
    }
    let mut index = 0;
    for character in originele_sequence.chars()  {
        if character != nieuw_sequence[index] {
            return false;
        }
        index += 1;
    }
    //alles gecheckt en alles klopt. 
    true
}

fn test_sequence_recursief(sequence: &str, test_sequence: &mut Vec<char>, index_vraagtekens: &[usize], acceptabele_inputs: &Vec<char>) -> Option<Vec<char>> {
    if acceptabele_inputs.len() == 1 {
        test_sequence[0] = acceptabele_inputs[0];
        if sequence_herproduceren(sequence, test_sequence) {
            return Some(test_sequence.clone());
        }
        //met 1 mogelijke input hoeven we niet (recursief) verder te zoeken
        return None;
    }
    if index_vraagtekens.len() <= 1 {
        for charachter in acceptabele_inputs {
            test_sequence[index_vraagtekens[0]] = *charachter;
            if sequence_herproduceren(sequence, test_sequence) {
                return Some(test_sequence.clone());
            }
        }
        return None;
    }
    //kijk altijd de eerste waarde dat gevonden kan worden in de test_sequence
    for character in acceptabele_inputs {
        test_sequence[index_vraagtekens[0]] = *character;
        if let Some(uitkomst) = test_sequence_recursief(sequence, test_sequence, &index_vraagtekens[1..], acceptabele_inputs) {
            return Some(uitkomst);
        }
    }
    None
}
//acceptabele inputs zijn: r, o, y, g, b, v
fn kortste_sequence(sequence: &str) -> Option<Vec<char>> {
    let mut output = vec!['r';sequence.chars().count()];
    //eerste aanpak is naïef en zoekt de hele lijst door alle acceptabele inputs. 
    //we hebben in feite niet alle inputs nodig, maar alleen de inputs dat aanwezig is. 
    //wanneer door de lijst gaan ittereren, alleen de sequence testen als we een letter vinden ('?' opslaan in vector)
    //als door het hele lijst zijn en alleen '?' gevonden zijn, gebruiken we wel 'r' als input.
    // alle acceptabele inputs (als rusts array): ['r', 'o', 'y', 'g', 'b', 'v']

    let mut index = 0;
    let mut index_vraagtekens: Vec<usize> = Vec::new();
    let mut bekeken_inputs = Vec::new();
    for character in sequence.chars() {
        if character == '?' {
            index_vraagtekens.push(index);
        }
        else {
            bekeken_inputs.push(character);
            match test_sequence_recursief(sequence, &mut output, &index_vraagtekens, &bekeken_inputs) {
                Some(vector) => {
                    //dit is de kortste sequence dat je kan vinden!
                    return Some(vector)
                },
                None => (),
            }
        }
        index += 1;
    }
    //neem aan dat we een sequence kunnen vinden. zo niet, returnen we wel een None. 
    None
}
pub fn taak1(input: &Vec<&str>) -> Option<u32> {
    let mut aantal_instructies: u32 = 0;
    for string in input {
        let instructies = kortste_sequence(*string)?;
        aantal_instructies += u32::try_from(instructies.len()).ok()?;
    }
    Some(aantal_instructies)
}
#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_read_txt() {
        let content = get_input("../testInputDay4.txt");//een aanmaken
        let input = input_to_vector(&content);
        let verwachte_input = ["rgbrgbrgbr", "?rv", "o??v???y", "??bg?v??", "??b?????", "???"].to_vec();
        assert_eq!(input, verwachte_input);
        //dit is eerder getest, maar test het wel nogmaals
        let output = taak1(&input);
        let verwachte_output = 16;
        match output {
            Some(waarde) =>{
                assert_eq!(waarde, verwachte_output);
            },
            None => {panic!("geen patroon kunnen vinden?!")},
        }
    }

    #[test]
    fn test_lijn1() {
        let input = ["rgbrgbrgbr"].to_vec();
        let verwachte_output = 3;
        if let Some(output) = taak1(&input) {
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_lijn2() {
        let input = ["?rv"].to_vec();
        let verwachte_output = 2;
        if let Some(output) = taak1(&input) {
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_lijn3() {
        let input = ["o??v???y"].to_vec();
        let verwachte_output = 5;
        if let Some(output) = taak1(&input) {
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_lijn4() {
        let input = ["??bg?v??"].to_vec();
        let verwachte_output = 4;
        if let Some(output) = taak1(&input) {
            assert_eq!(output, verwachte_output);
        }
    }

    #[test]
    fn test_lijn5() {
        let input = ["??b?????"].to_vec();
        let verwachte_output = 1;
        if let Some(output) = taak1(&input) {
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_lijn6 () {
        let input = ["???"].to_vec();
        let verwachte_output = 1;
        if let Some(output) = taak1(&input) {
            assert_eq!(output, verwachte_output);
        }
    }
    #[test]
    fn test_voorbeeld() {
        let input = ["rgbrgbrgbr", "?rv", "o??v???y", "??bg?v??", "??b?????", "???"].to_vec();
        //sequence maakt in principe niet uit, als het maar het kortste code is
        let verwachte_output = 16;
        if let Some(output) = taak1(&input) {
            assert_eq!(output, verwachte_output);
        }
    }
}
