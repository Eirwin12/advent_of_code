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

use std::collections::HashMap;

use crate::day7::TakenInputs::{Gemiddelde, Offset};

fn determinant_matrix(matrix: &Vec<Vec<f32>>) -> Option<f32> {
    //doe dit recursief (steeds kleinere matrices oplossen o.b.v. originele matrix). gekozen lijn boeit ook niet, dus we gaan gwn de bovenste lijn pakken. 
    //eerst veiligheids checks: beide vectoren moeten even lang zijn, anders is er oneindig/geen antwoorden EN 
    if matrix.len() == matrix[0].len() || matrix.len()<=1 {
        return None;
    }
    let mut nieuw_matrix: Vec<Vec<f32>> = Vec::new();
    //de rij blijft altijd hetzelfde! de kollomn verplaatst
    let mut uitkomst = 0_f32;
    for i in 0..matrix.len() {
        //als er wordt vermenigvuldigt met 0, kan dit allemaal geskipt wordne
        if matrix[0][i] == 0_f32 {
            return Some(0_f32);
        }
        //maak een nieuw matrix voor de recursieve functie, maar moet index i negeren
        for j in i+1..matrix.len() {
            nieuw_matrix.push(Vec::new());
            for k in 0..matrix[j].len() {//j zou hetzelfde lengte moeten zijn als 0, maar consistentie 
                if k == i {
                    continue;
                }
                nieuw_matrix[j].push(matrix[j][k]);
            }
        }
        //nieuwe (kleinere) matrix gemaakt. nu de uitkomst berekenen!
        //hopelijk (-1)^0 = 1, (-1)^1 = -1, (-1)^2 = 1, etc. 
        uitkomst += (-1_f32).powf(i as f32) * matrix[0][i] * determinant_matrix(&nieuw_matrix)?;
    }
    Some(uitkomst)
}

enum TakenInputs<'a> {
    Offset([&'a str;2], (f32, f32)),
    Gemiddelde([&'a str;3]),
}

pub fn taak2(input: &Vec<&str>, eind_woord: &str) -> Option<(i32, i32)> {
    //eerste taak is om de inputs verdelen naar de enum. m.b.v. enum is het velen malen makkelijker om daarna de matrix in te vullen. 
    let mut bekende_coordinaten: HashMap<_, (f32, f32)> = HashMap::new();
    let mut sommen = Vec::new();
    for lijn in input {
        let mut iterator = lijn.split(" ");// misschien hier ook splitsen voor de letter ',' scheelt like 1-2 lijnen later en meer gebruik van .skip(n).
        let punt1 = iterator.next()?;
        iterator.next();//geskipte woord is 'is'. 
        let instructie = iterator.next()?;//De volgende woord moet ook bestaan, maar return wel direct als een None gevonden is. 
        /* dit kan 3 verschillende strings zijn: 
         *    'at' geeft de coördinaat (volgende is x,y)
         *    direct een coördinaat (x,y van X)
         *    'between' tussen twee punten (X and Y)
         *  */
        //  println!("instructie: {}", instructie);
         match instructie {
            "at" => {
                let coordinaten: Vec<&str> = iterator.next().unwrap().split(",").collect();
                bekende_coordinaten.insert(punt1, (coordinaten[0].parse::<f32>().unwrap(), coordinaten[1].parse::<f32>().unwrap()));
            }
            "between" => {
                let punt2 = iterator.next()?; // als ik hier al een None krijg, dan kan ik zoiezo niet door. 
                iterator.next();//skip de woord 'and'
                let punt3 = iterator.next()?;
                sommen.push(TakenInputs::Gemiddelde([punt1, punt2, punt3]));
            }
            //er zijn alleen de derde mogelijkheid, kan veel verschillende strings zijn (elk mogelijk getal,elk mogelijk getal), maak dit de 'normaal case'
            //de aanname is nu dus dat de inputs correct zijn!!
            _ => {
                let offset_coordinaat_s = instructie.split(",").collect::<Vec<&str>>();
                iterator.next(); // text is from;
                sommen.push(TakenInputs::Offset([punt1, iterator.next().unwrap()], (offset_coordinaat_s[0].parse::<f32>().unwrap(), offset_coordinaat_s[1].parse::<f32>().unwrap())));
            }
        }
    }
    //ok, nu gaan we de mega matrix maken. 
    //voor het opbouwen van de matrix, moet de precieze index onthouden worden. om dit te doen, wordt een hashmap gebruikt
    let mut index_matrix: HashMap<_, usize> = HashMap::new();
    let mut matrix_x: Vec<Vec<f32>> = Vec::new();
    let mut matrix_y: Vec<Vec<f32>> = Vec::new();
    let mut vector_output: Vec<[f32;2]> = Vec::new();
    let mut index = 1;
    index_matrix.insert(eind_woord, 0); // X zit altijd in de eerste rij/kolom. maakt het makkelijk om de output te berekenen. 
    for (inner_index, taak) in sommen.iter().enumerate() {
        if matrix_x.is_empty() {
            matrix_x.push(vec![0_f32;1]);
            matrix_y.push(vec![0_f32;1]);
        }
        else {
            matrix_x.push(vec![0_f32;matrix_x[0].len()]);
            matrix_y.push(vec![0_f32;matrix_x[0].len()]);
        }
        let mut output = [0_f32;2];
        match taak {
            //prefill de buffer met nullen. 
            Offset(punten, (offsetx, offsety)) => {
                output[0] = *offsetx;
                output[1] = *offsety;
                //normaal punt1 = punt2 + offset (x en y), dus offset = punt1 - punt2 als ik een punt vind, dan plaatsen we de punt naar voren.
                for (i, punt) in punten.iter().enumerate() {
                    let coordinaat = bekende_coordinaten.get(punt);
                    match coordinaat {
                        Some((x, y)) => {
                            if i == 0 {
                                output[0] -= x;
                                output[1] -= y;
                            }
                            else {
                                output[0] += x;
                                output[1] += y;
                            }
                        },
                        //als de output niet bekend is, dan moet het in de matrix.
                        None => {
                            let index_o = index_matrix.get(punt);
                            match index_o {
                                Some(index_outer) => {
                                    //zit al in de buffer, dus gwn invullen
                                    if i == 0 {
                                        matrix_x[inner_index][*index_outer] = 1_f32;
                                        matrix_y[inner_index][*index_outer] = 1_f32;
                                    }
                                    else {
                                        matrix_x[inner_index][*index_outer] = -1_f32;
                                        matrix_y[inner_index][*index_outer] = -1_f32;
                                    }
                                }
                                
                                None => {
                                    for i in 0..matrix_x.len() {
                                        matrix_x[i].push(0_f32);
                                        matrix_y[i].push(0_f32);
                                    }
                                    if i == 0 {
                                        matrix_x[inner_index].push(1_f32);
                                        matrix_y[inner_index].push(1_f32);
                                    }
                                    else {
                                        matrix_x[inner_index].push(-1_f32);
                                        matrix_y[inner_index].push(-1_f32);
                                    }
                                    index_matrix.insert(punt, index);
                                    index += 1;
                                }
                            }
                        }
                    }
                }
                vector_output.push(output);
            }
            Gemiddelde(punten) => {
                //normaal punt1 = punt2*1/2 + punt3*1/2, dus 0 = punt2*1/2 + punt3*1/2 - punt1
                for (i, punt) in punten.iter().enumerate() {
                    let coordinaat = bekende_coordinaten.get(punt);
                    match coordinaat {
                        Some((x, y)) => {
                            if i == 0 {
                                output[0] += x;
                                output[1] += y;
                            }
                            else {
                                output[0] -= x * 0.5_f32;
                                output[1] -= y * 0.5_f32;
                            }
                        },
                        //als de output niet bekend is, dan moet het in de matrix.
                        None => {
                            let index_o = index_matrix.get(punt);
                            match index_o {
                                Some(index_outer) => {
                                    if i == 0 {
                                    //zit al in de buffer, dus gwn invullen
                                        matrix_x[inner_index][*index_outer] = -1_f32;
                                        matrix_y[inner_index][*index_outer] = -1_f32;
                                    }
                                    else {
                                        matrix_x[inner_index][*index_outer] = 0.5_f32;
                                        matrix_y[inner_index][*index_outer] = 0.5_f32;
                                    }
                                }
                                None => {
                                    for i in 0..matrix_x.len() {
                                        matrix_x[i].push(0_f32);
                                        matrix_y[i].push(0_f32);
                                    }
                                    if i == 0 {
                                        matrix_x[inner_index].push(-1_f32);
                                        matrix_y[inner_index].push(-1_f32);
                                    }
                                    else {
                                        matrix_x[inner_index].push(0.5_f32);
                                        matrix_y[inner_index].push(0.5_f32);
                                    }
                                    index_matrix.insert(punt, index);
                                    index += 1;
                                }
                            }
                        }
                    }
                }
                vector_output.push(output);
            }
        }
    }
    //eeh, nu heb ik de matrix lmao
    //X is in (0, 0), dus in matrix (1, 1). om de antwoord van X te bepalen, moet Det1/Det, dus normale determinant van de matrix en Det1 = determinant van de matrix, maar kollom1 vervangen
    let determinant = [determinant_matrix(&matrix_x)?, determinant_matrix(&matrix_y)?];
    println!("matrix rijen: {}, matrix kolommen: {}", matrix_x.len(), matrix_x[0].len());
    for i in 0..matrix_x[0].len() {
        matrix_x[0][i] = vector_output[i][0];
        matrix_y[0][i] = vector_output[i][1];
    }
    let determinant1 = [determinant_matrix(&matrix_x)?, determinant_matrix(&matrix_y)?];
    Some(((determinant1[0]/determinant[0]) as i32, (determinant1[1]/determinant[1]) as i32))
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
