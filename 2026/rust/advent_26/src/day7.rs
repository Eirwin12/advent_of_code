use std::fs;

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}

// fn rec_coordinaten_vinden(input: Vec<&str>)

pub fn taak1(input: &Vec<&str>, eind_woord: &str) -> Option<(i32, i32)> {
    'buiten: for lijn in input {
        let mut iterator = lijn.split(" ");// misschien hier ook splitsen voor de letter ',' scheelt like 1-2 lijnen later en meer gebruik van .skip(n).
        let Some(woord) = iterator.next()  else {
            continue 'buiten;
        };
        if woord != eind_woord {
            // call de recursieve functie
            continue 'buiten;
        }
        iterator.next();
        let instructie = iterator.next()?;//geskipte woord is 'is'. De volgende woord moet ook bestaan, maar return wel direct als een None gevonden is. 
        /* dit kan 3 verschillende strings zijn: 
         *    'at' geeft de coördinaat (volgende is x,y)
         *    direct een coördinaat (x,y van X)
         *    'between' tussen twee punten (X and Y)
         *  */
        //  println!("instructie: {}", instructie);
         match instructie {
            "at" => {
                let coordinaten: Vec<&str> = iterator.next().unwrap().split(",").collect();
                return Some((coordinaten[0].parse::<i32>().unwrap(), coordinaten[1].parse::<i32>().unwrap()));
            }
            "between" => {
                let coordinaat1 = taak1(input, iterator.next().unwrap())?; // als ik hier al een None krijg, dan kan ik zoiezo niet door. 
                iterator.next();//skip de woord 'and'
                let coordinaat2 = taak1(input, iterator.next().unwrap())?;
                return Some(((coordinaat1.0 + coordinaat2.0)/2, (coordinaat1.1 + coordinaat2.1)/2));
            }
            //er zijn alleen de derde mogelijkheid, kan veel verschillende strings zijn (elk mogelijk getal,elk mogelijk getal), maak dit de 'normaal case'
            //de aanname is nu dus dat de inputs correct zijn!!
            _ => {
                let offset_coordinaat_s = instructie.split(",").collect::<Vec<&str>>();
                // println!("{:?}", offset_coordinaat_s);
                let mut offset_coordinaat = Vec::new();
                for waarde_s in offset_coordinaat_s {
                    if waarde_s.chars().next().unwrap() == '-' {
                        let temp = waarde_s.chars().skip(1).collect::<Vec<char>>();
                        offset_coordinaat.push(-1* temp.into_iter().collect::<String>().parse::<i32>().unwrap());
                    }
                    //anders is het een '+ teken
                    else {
                        let temp = waarde_s.chars().collect::<Vec<char>>();
                        offset_coordinaat.push(temp.into_iter().collect::<String>().parse::<i32>().unwrap());
                        // let temp = waarde_s.chars().skip(1).collect::<Vec<&str>>();
                        // offset_coordinaat.push(temp[0].parse::<i32>().unwrap());
                    }
                }
                iterator.next(); // text is from;
                let Some(coordinaat) = taak1(input, iterator.next().unwrap()) else {return None};
                return Some((coordinaat.0 + offset_coordinaat[0], coordinaat.1 + offset_coordinaat[1]));
            }
         }
    }
    //eindpunt niet in de lijst gevonden
    println!("geen punt genaamd {eind_woord}");
    None
}

pub fn taak2(input: &Vec<&str>, eind_woord: &str) -> Option<(i32, i32)> {

    //idk, denk niet dat dit werkt. mijn brein is te dood hiervoor
    'buiten: for lijn in input {
        let mut iterator = lijn.split(" ");// misschien hier ook splitsen voor de letter ',' scheelt like 1-2 lijnen later en meer gebruik van .skip(n).
        let mut iterator2 = iterator.clone().collect::<String>().split(|c: &str| c == "isat" || c == "is" || c == "isbetween" || c == "from" || c == "and");//heeft punten en coördinaten
        let mut vector = iterator2.collect::<Vec<&str>>();
        
        let Some(woord) = iterator.next()  else {
            continue 'buiten;
        };
        if woord != eind_woord {
            // call de recursieve functie
            continue 'buiten;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_read_txt() {
        let input = get_input("../testInputDay7.txt");
        let input = input.lines().collect::<Vec<&str>>();//een aanmaken
        //dit is eerder getest, maar test het wel nogmaals
        let Some(output) = taak1(&input, "SHOVEL") else {panic!("dit kan niet gebeuren")};
        assert_eq!(output, (10185,13797));
    }

    #[test]
    fn test_voorbeeld1_t1() {
        let input = vec!["X is at 123,456", "Y is -2,+8 from X", "Z is between X and Y"];
        let verwachte_output = [(123,456), (121,464), (122,460)];
        let mut index = 0;
        for character in ["X", "Y", "Z"] {
            let Some(output) = taak1(&input, character) else {panic!("dit kan niet gebeuren")};
            assert_eq!(output, verwachte_output[index]);
            index += 1;
        }
    }
    #[test]
    fn test_voorbeeld2_t1() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B".lines().collect();
        let verwachte_output = (10185,13797);
        let Some(output) = taak1(&input, "SHOVEL") else {panic!("dit kan niet gebeuren")};
        assert_eq!(output, verwachte_output);
    }
}
