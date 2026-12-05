use std::{fs};

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}
pub fn input_to_vector(content: &str) ->Vec<&str> {
    content.lines().collect()
}
pub fn input_to_string(content: &str) -> String {
    let content = content.replace("\n", "");
    content.replace("\r", "")
}
fn sequence_herproduceren(originele_sequence: &str, test_sequence: &Vec<char>) -> bool {
    let mut nieuw_sequence: Vec<char> = Vec::new();
    while nieuw_sequence.len() < originele_sequence.chars().count() {
        nieuw_sequence.extend(test_sequence);
        // //println!("sequence is geupdate naar: {:?}", nieuw_sequence);
    }
    let mut index = 0;
    for character in originele_sequence.chars()  {
        if character != '?' && character != nieuw_sequence[index] {
            // //println!("vanaf {:?} is de sequence verkeerd", nieuw_sequence[0..(index+1)].to_vec());
            return false;
        }
        index += 1;
    }
    //alles gecheckt en alles klopt. 
    //println!("de sequence: {:?} heeft gewerkt", nieuw_sequence[0..index].to_vec());
    true
}

fn test_sequence_recursief(sequence: &str, test_sequence: &mut Vec<char>, index_vraagtekens: &[usize], acceptabele_inputs: &Vec<char>) -> Option<Vec<char>> {
    //println!("bekeken indexen: {:?}", index_vraagtekens);
    //println!("test_seq is: {:?}", test_sequence);
    if acceptabele_inputs.len() == 1 {
        test_sequence[0] = acceptabele_inputs[0];
        if sequence_herproduceren(sequence, test_sequence) {
            return Some(test_sequence.clone());
        }
        //met 1 mogelijke input hoeven we niet (recursief) verder te zoeken
        return None;
    }
    if index_vraagtekens.len() == 0 {
        //we hebben alleen letters tegen gekomen, dus we kunnen gelijk checken!
        //als het goed is, is alle letters al ingevuld (buiten deze functie), dus geen recursie, maar gelijk checken. 
        return if sequence_herproduceren(sequence, test_sequence) {Some(test_sequence.clone())} else {None};
    }
    // //println!("lengte van indexen: {}", index_vraagtekens.len());
    if index_vraagtekens.len() == 1 {
        //println!("originele sequence is: {:?}", sequence);
        for charachter in acceptabele_inputs {
            test_sequence[index_vraagtekens[0]] = *charachter;
            //println!("test {:?}", test_sequence);
            if sequence_herproduceren(sequence, test_sequence) {
                //println!("geef de {:?} door", test_sequence);
                // //println!("sequence: {:?} heeft gewerkt", test_sequence);
                return Some(test_sequence.clone());
            }
        }
        //println!("geen sequence kunnen vinden1");
        return None;
    }
    //kijk altijd de eerste waarde dat gevonden kan worden in de test_sequence
    let mut uitkomst:Vec<char> = vec!['r';sequence.chars().count()];
    for character in acceptabele_inputs {
        test_sequence[index_vraagtekens[0]] = *character;//.last().unwrap()                             //..index_vraagtekens.len()-1
        if let Some(uitkomst_s) = test_sequence_recursief(sequence, test_sequence, &index_vraagtekens[1..], acceptabele_inputs) {
            if uitkomst_s.len() < uitkomst.len() {
                uitkomst = uitkomst_s;
            }
        }
        else {
            //println!("geen sequence op dit moment");
        }
    }
    if uitkomst == vec!['r';sequence.chars().count()] {
        //println!("geen sequence kunnen vinden2");
        None
    }
    else {
        Some(uitkomst)
    }
}
//acceptabele inputs zijn: r, o, y, g, b, v
fn kortste_sequence(sequence: &str) -> Option<Vec<char>> {
    let mut output = Vec::new();
    //eerste aanpak is naïef en zoekt de hele lijst door alle acceptabele inputs. 
    //we hebben in feite niet alle inputs nodig, maar alleen de inputs dat aanwezig is. 
    //wanneer door de lijst gaan ittereren, alleen de sequence testen als we een letter vinden ('?' opslaan in vector)
    //als door het hele lijst zijn en alleen '?' gevonden zijn, gebruiken we wel 'r' als input.
    // alle acceptabele inputs (als rusts array): ['r', 'o', 'y', 'g', 'b', 'v']

    let mut index = 0;
    let mut index_vraagtekens: Vec<usize> = Vec::new();
    let mut bekeken_inputs = Vec::new();
    for characters in sequence.chars() {
        if characters != '?' && !bekeken_inputs.contains(&characters) {
            bekeken_inputs.push(characters);
        }
    }
    if bekeken_inputs.is_empty() {
        bekeken_inputs.push('r');
    }
    //println!("dit moet {} repeteren", sequence.chars().count());
    for character in sequence.chars() {
        //println!("we kijken nu naar {character}");
        if character == '?' {
            index_vraagtekens.push(index);
            output.push('r');
        }
        else {
            //de laatste letter dat ik vind komt op het eind.
            //println!("we voegen '{character}' toe");
            output.push(character);
        }
        match test_sequence_recursief(sequence, &mut output, &index_vraagtekens, &bekeken_inputs) {
            Some(vector) => {
            //dit is de kortste sequence dat je kan vinden!
            //println!("toch een sequence kunnen vinden?, dit is: {:?}", vector);
            return Some(vector)
            },
            None => (),
        }
        index += 1;
    }
    // println!("sequence {:?} kan niet gevonden worden", sequence);
    //neem aan dat we een sequence kunnen vinden. zo niet, returnen we wel een None. 
    None
}
pub fn taak1(input: &Vec<&str>) -> Option<u32> {
    let mut aantal_instructies: u32 = 0;
    for string in input {
        let instructies = kortste_sequence(*string);
        match instructies {
            Some(aantal) => aantal_instructies += u32::try_from(aantal.len()).ok()?,
            //als we het niet kunnen vinden, dan is de gevonden pad wel de kortste sequence. 
            _ => aantal_instructies += u32::try_from(string.chars().count()).ok()?,
        }
    }
    Some(aantal_instructies)
}

pub fn taak2(input: &str) -> Option<u32>{
    let instructies = kortste_sequence(input);
    match instructies {
        Some(aantal) => Some(u32::try_from(aantal.len()).ok()?),
        //als we het niet kunnen vinden, dan is de gevonden pad wel de kortste sequence. 
        _ => Some(u32::try_from(input.chars().count()).ok()?),
    }

}


pub fn strings_overlappen(input: &str) -> u32 {
    'outer: for stap_grootte in 1..input.chars().count()-1 {
        let mut sequence = input.chars().take(stap_grootte).collect::<Vec<char>>();
        //nu heb ik de eerste 'stap_grootte' aantal charakters. loop nu door de hele string door en kijk of er overlap is
        let mut index_sequence = 0;
        let mut nieuw_sequence = Vec::new();

        for charakters in input.chars() {
            if sequence[index_sequence] == charakters {
                nieuw_sequence.push(charakters);
            }
            else if charakters != '?' && sequence[index_sequence] != '?' {
                //de letter in sequence is al bezet!. continue naar de volgende iteratie, omdat een patroon hiervan niet meer mogelijk is. 
                continue 'outer; 
            }
            //de enige 'cases' dat over zijn, zijn dat charakter een '?' is of de sequence een '?' heeft. 
            //de karakter dat niet '?' moet opgeslagen worden!
            else {
                nieuw_sequence.push(if charakters == '?' {sequence[index_sequence]} else {charakters});
            }
            if index_sequence + 1 >= sequence.len() {
                index_sequence = 0;
                sequence = nieuw_sequence;
                nieuw_sequence = Vec::new();
            }
            else {
                index_sequence += 1;
            }
            // println!("sequence: {:?}\nnieuw sequence: {:?}", sequence, nieuw_sequence);
        }
        //als ik natuurlijk uit de loop ben gekomen, betekent dit dat ik een patroon heb dat over het hele string geplaatst kan worden. 
        //kan misschien '?' hebben, maar dat boeit niet, wat telt is dat een patroon gevonden is
        
        //moet nog wel iets vinden om de nieuwe sequence (heeft nog mogelijk nieuwe data) en originele sequence combineren.
        //eigenlijk, is niet nodig! we hebben de lengte al!!
        return u32::try_from(stap_grootte).ok().unwrap();
    }
    //als echt alle stappen bekeken is (behalve de laatste), dan betekent het dat er geen kortere patronen aanwezig is. return de volledige lengte van de input
    u32::try_from(input.chars().count()).ok().unwrap()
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
    fn test_lijn1_nieuw() {
        let input = "rgbrgbrgbr";
        let verwachte_output = 3;
        let output = strings_overlappen(input);
        assert_eq!(output, verwachte_output);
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
    #[test]
    fn test_combine_string() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        println!("{:?}", input);
        let nieuw_input = input_to_string(input);
        assert_eq!(nieuw_input, "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r");
        }

    #[test]
    fn test_long_string() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        // let nieuw_input = input_to_string(input);
        let verwachte_output = 16;
        let output = strings_overlappen(input);
        assert_eq!(output, verwachte_output);
    }
   
}
