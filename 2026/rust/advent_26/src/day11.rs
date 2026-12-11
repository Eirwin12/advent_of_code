use std::fs;

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}

fn parse_functie(som: &Vec<&str>, acc: i64) -> i64 {
    let iterator = som.into_iter().skip(2); //eerste 2 is altijd 'acc' en '='
    let getal: [i64;2];
    let getal_string : [&str;2];
    getal_string[0] = iterator.next().unwrap();
    if getal_string[0] == "acc" {
        getal[0] = acc;
    }
    else {
        getal[0] = getal_string.numeric();//of wat ook de manier is om van str naar nummers te gaan. 
    }
    let mut multiplier = 1;
    let sign = iterator.next().unwrap();
    if sign == '-' {
        multiplier = -1;
    }
    getal_string[1] = iterator.next().unwrap();
    if getal_string[1] == "acc" {
        getal[1] = acc;
    }
    else {
        getal[1] = getal_string.numeric();//of wat ook de manier is om van str naar nummers te gaan. 
    }
    //nu checken voor de optionele condities
    let Some(_) = iterator.next() else {
        return getal[0] + multiplier * getal[1];
    };
    let conditie_getallen: [i64;2];
    let getal_string = iterator.next().unwrap();
    if getal_string == "acc" {
        conditie_getallen[0] = acc;
    }
    else {
        conditie_getallen[0] = getal_string.numeric();//of wat ook de manier is om van str naar nummers te gaan. 
    }
    let richting = iterator.next().unwrap();
    let getal_string = iterator.next().unwrap();
    if getal_string == "acc" {
        conditie_getallen[1] = acc;
    }
    else {
        conditie_getallen[1] = getal_string.numeric();//of wat ook de manier is om van str naar nummers te gaan. 
    }
    // nu de laatste conditie uitvoeren
    if richting == ">" && conditie_getallen[0] > conditie_getallen[1] {
        getal[0] + multiplier * getal[1]
    }
    else if richting == "<" && conditie_getallen[0] < conditie_getallen[1] {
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
    }
    uitkomst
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
    }

}
