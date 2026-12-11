use std::fs;

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}

fn parse_functie(som: &Vec<&str>, acc: i64) -> i64 {
    let mut iterator = som.into_iter().skip(2); //eerste 2 is altijd 'acc' en '='
    let mut getal: [i64;2] = [0;2];
    let mut getal_string : [&str;2] = ["";2]    ;
    getal_string[0] = iterator.next().unwrap();
    if getal_string[0] == "acc" {
        getal[0] = acc;
    }
    else {
        getal[0] = getal_string[0].parse::<i64>().unwrap();//of wat ook de manier is om van str naar nummers te gaan. 
    }
    let mut multiplier = 1;
    let sign = iterator.next().unwrap();
    if *sign == "-" {
        multiplier = -1;
    }
    getal_string[1] = iterator.next().unwrap();
    if getal_string[1] == "acc" {
        getal[1] = acc;
    }
    else {
        getal[1] = getal_string[1].parse::<i64>().unwrap();//of wat ook de manier is om van str naar nummers te gaan. 
    }
    //nu checken voor de optionele condities
    let Some(_) = iterator.next() else {
        return getal[0] + multiplier * getal[1];
    };
    let mut conditie_getallen: [i64;2] = [0;2];
    let getal_string = iterator.next().unwrap();
    if *getal_string == "acc" {
        conditie_getallen[0] = acc;
    }
    else {
        conditie_getallen[0] = getal_string.parse::<i64>().unwrap();//of wat ook de manier is om van str naar nummers te gaan. 
    }
    let richting = iterator.next().unwrap();
    let getal_string = iterator.next().unwrap();
    if *getal_string == "acc" {
        conditie_getallen[1] = acc;
    }
    else {
        conditie_getallen[1] = getal_string.parse::<i64>().unwrap();//of wat ook de manier is om van str naar nummers te gaan. 
    }
    // nu de laatste conditie uitvoeren
    if *richting == ">" && conditie_getallen[0] > conditie_getallen[1] {
        getal[0] + multiplier * getal[1]
    }
    else if *richting == "<" && conditie_getallen[0] < conditie_getallen[1] {
        getal[0] + multiplier * getal[1]
    }
    else {
        acc
    }
}

pub fn taak1(input: &str, start: i64) -> i64 {
    let mut uitkomst = start;
    for lijn in input.lines() {
        uitkomst = parse_functie(&lijn.split(" ").collect::<Vec<&str>>(), uitkomst);
        println!("tussenantwoord: {uitkomst}");
    }
    uitkomst
}

enum ResultParse{
    Antwoord(i64),
    MeerdereAntwoorden((i64, i64)),
}

fn parse_functie_inv(som: &Vec<&str>, acc: i64) ->  ResultParse{
    //de instructies omgekeerd:
    //acc_n = acc_o + X --> acc_n - X = acc_o -> acc_o = acc_n - X
    //acc_n = X - acc_o --> acc_o = X - acc_n -> acc_o = X - acc_n
    let mut iterator = som.into_iter().skip(2); //eerste 2 is altijd 'acc' en '='
    let mut getal: [i64;2] = [0;2];
    let mut getal_string : [&str;2] = ["";2]    ;
    getal_string[0] = iterator.next().unwrap();
    if getal_string[0] == "acc" {
        getal[0] = acc;
    }
    else {
        getal[0] = getal_string[0].parse::<i64>().unwrap();
    }
    iterator.next();
    getal_string[1] = iterator.next().unwrap();
    //'acc' kan alleen hier zijn als het erafgetrokken wordt, dus er hoeft niet per se expliciet gekeken worden naar '-' tekens. 
    if getal_string[1] == "acc" {
        getal[1] = acc;
    }
    else {
        getal[1] = getal_string[1].parse::<i64>().unwrap();
    }
    //nu checken voor de optionele condities
    let Some(_) = iterator.next() else {
        return ResultParse::Antwoord(getal[0] - getal[1]);
    };
    let mut conditie_getallen: [i64;2] = [0;2];
    let getal_string = iterator.next().unwrap();
    if *getal_string == "acc" {
        conditie_getallen[0] = acc;
    }
    else {
        conditie_getallen[0] = getal_string.parse::<i64>().unwrap();
    }
    let richting = iterator.next().unwrap();
    let getal_string = iterator.next().unwrap();
    if *getal_string == "acc" {
        conditie_getallen[1] = acc;
    }
    else {
        conditie_getallen[1] = getal_string.parse::<i64>().unwrap();
    }
    // nu de laatste conditie uitvoeren
    //twee getallen kunnen returned worden alleen als het output niet aan de conditie voldoet.
    //als het niet voldoet, dan werd het origineel overgeslagen, maar de instructie zelf kan zelf ook de benodigde waarde genereren (onze acc). 
    if *richting == ">" {
        if !(acc > conditie_getallen[1]) {
            let oude_acc = getal[0] - getal[1];
            //nu ik ernaar kijk, index 0 is altijd de plaats van oude acc, dus die hoeven we eigenlijk niet op te slaan
            if oude_acc > conditie_getallen[1] {
                //dit is een mogelijke input en moet doorgegeven worden!
                ResultParse::MeerdereAntwoorden((acc, oude_acc))
            }
            else {
                ResultParse::Antwoord(acc)
            }
        }
        else {
            ResultParse::Antwoord(getal[0] - getal[1])
        }
    }
    else if *richting == "<"{
        if !(acc < conditie_getallen[1]) {
            let oude_acc = getal[0] - getal[1];
            if oude_acc < conditie_getallen[1] {
                ResultParse::MeerdereAntwoorden((acc, oude_acc))
            }
            else {
                ResultParse::Antwoord(acc)
            }
        }
        else {
            ResultParse::Antwoord(acc)
        }
    }
    else {
        ResultParse::Antwoord(acc)
    }
}
use std::collections::{VecDeque, HashSet};

pub fn taak2(input: &str, eind_waarde: i64) ->u32 {
    let mut input_waarden = VecDeque::new();
    // let mut bekeken_waarden = HashSet::new();
    input_waarden.push_back(eind_waarde);
    // bekeken_waarden.insert(eind_waarde);
    let mut aantal = 1;
    for lijn in input.lines().rev() {
        for _ in 0..aantal {
            let waarde = input_waarden.pop_front().unwrap();
            let output_waardes = parse_functie_inv(&lijn.split(" ").collect::<Vec<&str>>(), waarde);
            match output_waardes {
                ResultParse::Antwoord(i) => {
                    if !input_waarden.contains(&i) {
                        input_waarden.push_back(i);
                    }
                },
                ResultParse::MeerdereAntwoorden((i, j)) => {
                    let mut teller_verhogen = false;
                    if !input_waarden.contains(&i) {
                        input_waarden.push_back(i);
                        teller_verhogen = true;
                    }
                    if !input_waarden.contains(&j) {
                        input_waarden.push_back(j);
                        aantal += if teller_verhogen {1} else {0};
                    }
                }
            }
        }
    }
    println!("alle outputs: \n{:?}", input_waarden);
    u32::try_from(input_waarden.len()).unwrap()
}

#[cfg(test)]
mod tests {
    use std::{assert_eq, panic};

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
    fn test_enkele_lijnen() {
        let input = "acc = acc + -3";
        let output = taak1(input, 11);
        assert_eq!(output, 8);
        let input = "acc = 93 - acc";
        let output = taak1(input, output);
        assert_eq!(output, 85);
        let input = "acc = acc + 10 if acc < 100";
        let output = taak1(input, 90);
        assert_eq!(output, 100);
        let output = taak1(input, output);
        assert_eq!(output, 100);
    }
    #[test]
    fn test_meerdere_instructies() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let output = taak1(input, 2026);
        assert_eq!(3545, output);
        panic!("voor het testen, niks meer");
    }
    #[test]
    fn test_meerdere_instructies_locatie_id() {
        let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let output = taak2(input, 2026);
        assert_eq!(output, 40);
        // panic!("voor het testen, niks meer");
    }
}
