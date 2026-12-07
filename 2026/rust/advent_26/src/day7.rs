use std::fs;

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}

// fn rec_coordinaten_vinden(input: Vec<&str>)

pub fn taak1(input: Vec<&str>, eind_woord: &str) -> Option<(i32, i32)> {
    'buiten: for lijn in input {
        let iterator = lijn.split(" ");// misschien hier ook splitsen voor de letter ',' scheelt like 1-2 lijnen later en meer gebruik van .skip(n).
        let Some(woord) = iterator.next()  else {
            continue 'buiten;
        };
        if woord != eind_woord {
            // call de recursieve functie
            continue 'buiten;
        }
        let instructie = iterator.skip(1).next()?;//geskipte woord is 'is'. De volgende woord moet ook bestaan, maar return wel direct als een None gevonden is. 
        /* dit kan 3 verschillende strings zijn: 
         *    'at' geeft de coördinaat (volgende is x,y)
         *    direct een coördinaat (x,y van X)
         *    'between' tussen twee punten (X and Y)
         *  */
         match instructie {
            "at" => {
                let coordinaten: Vec<&str> = iterator.next().unwrap().split(",").collect();
                return Some((coordinaten[0].parse::<i32>().unwrap(), coordinaten[1].parse::<i32>().unwrap()));
            }
            "between" => {
                let coordinaat1 = taak1(input, iterator.next().unwrap())?; // als ik hier al een None krijg, dan kan ik zoiezo niet door. 
                let coordinaat2 = taak1(input, iterator.skip(1).next().unwrap())?;//skip de woord 'and'
                return Some(((coordinaat1.0 + coordinaat2.0)/2, (coordinaat1.1, coordinaat2.1)/2));
            }
            //er zijn alleen de derde mogelijkheid, kan veel verschillende strings zijn (elk mogelijk getal,elk mogelijk getal), maak dit de 'normaal case'
            //de aanname is nu dus dat de inputs correct zijn!!
            _ => {
                let offset_coordinaat_s = iterator.next().unwrap().split(",").collect::<Vec<&str>>();
                let offset_coordinaat = Vec::new::<i32>();
                for eerste_symbool in offset_coordinaat_s {
                    if eerste_symbool.chars().next().unwrap() == '-' {
                        //let instructie_vec  = instructie_s.chars().skip(1).take(instructie_s.chars().count()-2).collect::<Vec<char>>();
                        offset_coordinaat.push(-1* eerste_symbool.chars().skip(1).collect::<&str>().parse::<i32>().unwrap());
                    }
                    //anders is het een '+ teken
                    else {
                        offset_coordinaat.push(eerste_symbool.chars().skip(1).collect::<&str>().parse::<i32>().unwrap());
                    }
                }
                iterator.next(); // text is from;
                let Some(coordinaat) = taak1(input, iterator.next().unwrap()) else {return None};
                return Some((coordinaat.0 + offset_coordinaat[0], coordinaat.1 + offset_coordinaat[1]));
            }
         }
    }
    for lijn in input.split(" ") {

    }
    //eindpunt niet in de lijst gevonden
    None
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_read_txt() {
        let output = get_input("../testInputDay7.txt").lines().collect::<Vec<&str>>();//een aanmaken
        //dit is eerder getest, maar test het wel nogmaals
        let Some(output) = taak1(input, "SHOVEL") else {panic!("dit kan niet gebeuren"); return};
        assert_eq!(output, (10185,13797));
    }

    #[test]
    fn test_voorbeeld1_t1() {
        let input = vec!["X is at 123,456", "Y is -2,+8 from X", "Z is between X and Y"];
        let verwachte_output = [(123,456), (121,464), (122,460)];
        let index = 0;
        for character in ["X", "Y", "Z"] {
            let Some(output) = taak1(input, character) else {panic!("dit kan niet gebeuren"); return};
            assert_eq!(output, verwachte_output[index]);
            index += 1;
        }
    }
    #[test]
    fn test_voorbeeld1_t1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B".lines().collect();
        let verwachte_output = (10185,13797);
        let Some(output) = taak1(input, "SHOVEL") else {panic!("dit kan niet gebeuren"); return};
        assert_eq!(output, verwachte_output);
    }
}
