use std::fs;

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}

pub struct Dag5 {
    pub input: String,
    pub instructies: Vec<InstructieUitvoeren>,
    pub start_nummer: u32,
}
#[derive(PartialEq)]
#[derive(Clone, Copy)]
#[derive(Debug)]
pub enum InstructieUitvoeren {
    Getal(u32),
    Vermenigvuldigen(u32),
    Delen(u32),
    Vervangen(u32, u32),//vervang getal 1 naar 2
    Octaal,
    Backspace,
}
// use substring::substring;
use std::collections::HashSet;

impl Dag5 {
    pub fn vul_instructies(&mut self) { 
        for instructie_s in self.input.split_whitespace() {
            //de haken zitten altijd bij het eerste + het laatste letter.
            let instructie_vec  = instructie_s.chars().skip(1).take(instructie_s.chars().count()-2).collect::<Vec<char>>();
            //als de instructie 1 lang is, dan is het een nummer
            // println!("instructie: {:?}", instructie_vec);
            if instructie_vec.len() == 1 {
                self.instructies.push(InstructieUitvoeren::Getal(instructie_vec[0].to_digit(10).unwrap()));
            }
            else if instructie_vec[0] == '*' {
                self.instructies.push(InstructieUitvoeren::Vermenigvuldigen(instructie_vec[1].to_digit(10).unwrap()));
            }
            else if instructie_vec[0] == '/' {
                self.instructies.push(InstructieUitvoeren::Delen(instructie_vec[1].to_digit(10).unwrap()));
            }
            else if instructie_vec[0] == 'o' { //o is de eerste char voor oct. geen andere overlap, dus dit is prima. 
                self.instructies.push(InstructieUitvoeren::Octaal);
            }
            else if instructie_vec[0] == 'b' { //b is de eerste char voor backspace. geen andere overlap, dus dit is prima. 
                self.instructies.push(InstructieUitvoeren::Backspace);
            }
            //alle instructies heb ik nu gehad, dus dit moet de pijl zijn. voor de zekerheid kan nog een if plaatsen. 
            else if instructie_vec[1] == '-' { //o is de eerste char voor oct. geen andere overlap, dus dit is prima. 
                self.instructies.push(InstructieUitvoeren::Vervangen(instructie_vec[0].to_digit(10).unwrap(), instructie_vec[3].to_digit(10).unwrap()));
            }
        }
    }
    //gekopiëerd van internet (https://stackoverflow.com/questions/41536479/how-do-i-split-an-integer-into-individual-digits)

    fn splits_nummers(n: usize, radix: usize) -> Vec<usize> {
        fn x_inner(n: usize, radix: usize, xs: &mut Vec<usize>) {
            if n >= radix {
                x_inner(n / radix,radix, xs);
            }
            xs.push(n % radix);
        }
        let mut xs = Vec::new();
        x_inner(n, radix, &mut xs);
        xs
    }

    fn instructies_uitvoeren(&self, uit_te_voeren_instr: &Vec<InstructieUitvoeren>) -> u32{
        println!("uit te voeren instructies: {:?}", uit_te_voeren_instr);

        let mut uitkomst = 0;
        for instructie in uit_te_voeren_instr {
            // println!("instructie: {:?}", instructie);
            match instructie {
                InstructieUitvoeren::Getal(n) => {
                    if uitkomst == 0 {
                        uitkomst = *n;
                    }
                    else {
                        uitkomst = uitkomst *10 + n;
                    }
                }
                InstructieUitvoeren::Vermenigvuldigen(n) =>{
                    uitkomst *= n;
                }
                InstructieUitvoeren::Delen(n) => {
                    uitkomst /= n;
                }
                InstructieUitvoeren::Octaal => {
                    let remainders = Dag5::splits_nummers(uitkomst as usize, 8);
                    let mut macht = u32::try_from(remainders.len()).ok().unwrap();
                    // println!("getal dat gesplitst moet worden: {uitkomst}\nmacht is {macht}");
                    // println!("remainder: {:?}", remainders);
                    uitkomst = 0;
                    for number in remainders {
                        // println!("nieuw macht: {}", (macht as i32)-1);
                        uitkomst += u32::try_from(number).ok().unwrap() * 10_u32.pow(macht-1);
                        macht -= 1;
                    }
                }
                InstructieUitvoeren::Backspace => {
                    //9/10 = 0, dus backspace is basically een deling door 10. 
                    uitkomst /= 10;
                }
                InstructieUitvoeren::Vervangen(n1, n2) => {
                    let remainder = Dag5::splits_nummers(uitkomst as usize, 10);
                    let mut macht = u32::try_from(remainder.len()).ok().unwrap();
                    uitkomst = 0;
                    for nummer in remainder {
                        if nummer == *n1 as usize {
                            uitkomst += n2 * u32::try_from(10_usize.pow(macht-1)).ok().unwrap();
                        }
                        else {
                            uitkomst += u32::try_from(nummer * 10_usize.pow(macht-1)).ok().unwrap();
                        }
                        macht -= 1;
                    }
                }
            }
            // println!("tussen output: {}", uitkomst);
        }
        println!("uitkomst: {uitkomst}");
        u32::try_from(uitkomst).ok().unwrap()
    }
    pub fn taak1(&self) -> u32{
        fn inner(structure: &Dag5, mut lijst_instructies: &mut Vec<InstructieUitvoeren>, max_lengte: usize, bekeken_index: usize, gezien_uitkomst: &mut HashSet<u32>) ->u32 {
            let mut uitkomst = structure.start_nummer;
            if bekeken_index == 0 {
                for instructie in &structure.instructies {
                    if let InstructieUitvoeren::Getal(_) = instructie {
                        lijst_instructies.push(*instructie);
                        let temp = Dag5::instructies_uitvoeren(&structure, &mut lijst_instructies);
                        if gezien_uitkomst.insert(temp) {
                            uitkomst+= temp;
                        }
                        uitkomst += inner(&structure, &mut lijst_instructies, max_lengte, bekeken_index+1, gezien_uitkomst);
                        lijst_instructies.pop();
                    }
                    else if let InstructieUitvoeren::Vervangen(n, _) = *instructie {
                        if n != 0 {
                            continue;
                        }
                        lijst_instructies.push(*instructie);
                        let temp = Dag5::instructies_uitvoeren(&structure, &mut lijst_instructies);
                        if gezien_uitkomst.insert(temp) {
                            uitkomst+= temp;
                        }
                        uitkomst += inner(&structure, &mut lijst_instructies, max_lengte, bekeken_index+1, gezien_uitkomst);
                        lijst_instructies.pop();
                    }
                    else {
                        continue;
                    };
                }
            }
            else if bekeken_index == max_lengte-1 {
                for instructie in &structure.instructies {
                    lijst_instructies.push(*instructie);
                    let temp = Dag5::instructies_uitvoeren(&structure, &mut lijst_instructies);
                    if gezien_uitkomst.insert(temp) {
                        uitkomst += temp;
                    }
                    lijst_instructies.pop();
                }
            }
            else {
                for instructie in &structure.instructies {
                    lijst_instructies.push(*instructie);
                    let temp = Dag5::instructies_uitvoeren(&structure, &mut lijst_instructies);
                    if gezien_uitkomst.insert(temp) {
                        uitkomst += temp;
                    }
                    uitkomst += inner(structure, &mut lijst_instructies, max_lengte, bekeken_index+1, gezien_uitkomst);
                    lijst_instructies.pop();
                }
                    
            }
            println!("{:?}", gezien_uitkomst);
            let mut ander_som = 0;
            for i in gezien_uitkomst.iter() {
                ander_som += i;
            }
            println!("{ander_som}");
            uitkomst

        }
        //in instructies zijn alle gekregen instructies opgeslagen, dus we moeten eigenlijk alle mogelijke combinaties krijgen vanuit deze instructies
        //enige verschil, is dat het eerste getal altijd
        let mut lijst_instructies: Vec<InstructieUitvoeren> = Vec::new();
        let mut gezien_uitkomst: HashSet<u32> = HashSet::new();
        gezien_uitkomst.insert(0);
        inner(self, &mut lijst_instructies, 3, 0, &mut gezien_uitkomst)
    }

    pub fn taak2(&self, max_digits: u32) -> u32 {
        fn inner(structure: &Dag5, mut lijst_instructies: &mut Vec<InstructieUitvoeren>, gezien_uitkomst: &mut HashSet<u32>, max_digits: u32) ->u32 {
            let mut uitkomst = structure.start_nummer;
            if lijst_instructies.is_empty() {
                //bijna onmogelijk om met het eerste instructie de max te bereiken
                for instructie in &structure.instructies {
                    lijst_instructies.push(*instructie);
                    let temp = Dag5::instructies_uitvoeren(&structure, &mut lijst_instructies);
                    if !gezien_uitkomst.insert(temp) {
                        continue;
                    }
                    uitkomst += inner(structure, &mut lijst_instructies, gezien_uitkomst, max_digits);
                    lijst_instructies.pop();
                }
            }
            else {
                for instructie in &structure.instructies {
                    lijst_instructies.push(*instructie);
                    let temp = Dag5::instructies_uitvoeren(&structure, &mut lijst_instructies);
                    if Dag5::splits_nummers(temp as usize, 10).len() >= max_digits as usize {
                        //als we meer digits hebben dan dat we kunnen zien, kunnen we dit instructie skippen. 
                        lijst_instructies.pop();
                    }
                    else if gezien_uitkomst.insert(temp){
                        uitkomst+= temp;
                    }
                    uitkomst += inner(structure, lijst_instructies, gezien_uitkomst, max_digits);
                    lijst_instructies.pop();
                }
            }
            println!("{:?}", gezien_uitkomst);
            // let mut ander_som = 0;
            // for i in gezien_uitkomst.iter() {
            //     ander_som += i;
            // }
            // println!("{ander_som}");
            uitkomst
        }
        let mut gezien_uitkomst: HashSet<u32> = HashSet::new();
        gezien_uitkomst.insert(0);
        let mut lijst_instructies: Vec<InstructieUitvoeren> = Vec::new();
        inner(&self, &mut lijst_instructies, &mut gezien_uitkomst, max_digits)
    }
}

impl Default for Dag5 {
    fn default() -> Self {
        Self {
            input: "".to_string(),
            instructies: Vec::new(),
            start_nummer: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{assert_eq};

use super::*;

    #[test]
    fn test_read_txt() {
        let mut input = Dag5 {input: get_input("../testInputDay5.txt"), instructies: Vec::new(), start_nummer: 0};
        input.vul_instructies();
        let output = input.taak1();
        assert_eq!(output, 4268);
    }

    #[test]
    fn test_met_lijst() {
        let mut input =Dag5 {input: "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string(), instructies: Vec::new(), start_nummer: 0};
        input.vul_instructies();
        let verwachte_instructies = vec![InstructieUitvoeren::Getal(9), InstructieUitvoeren::Vermenigvuldigen(9), InstructieUitvoeren::Delen(2), InstructieUitvoeren::Vervangen(1, 9), InstructieUitvoeren::Octaal, InstructieUitvoeren::Backspace];
        assert_eq!(input.instructies, verwachte_instructies);
        let output = input.taak1();
        let verwachte_output: u32 = 4268;
        assert_eq!(output, verwachte_output);
    }

    #[test]
    fn test_taak2() {
        let mut input =Dag5 {input: "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string(), instructies: Vec::new(), start_nummer: 0};
        input.vul_instructies();
        let output = input.taak2(5);
        let verwachte_output: u32 = 35332647;
        assert_eq!(output, verwachte_output);
    }
    
    #[test]
    fn test_methods() {
        let mut input = Dag5 {input: "".to_string(), instructies: Vec::new(), start_nummer: 0};
        input.vul_instructies();
        let output = input.instructies_uitvoeren(&vec![InstructieUitvoeren::Getal(9), InstructieUitvoeren::Getal(9)]);
        assert_eq!(output, 99);
        let output = input.instructies_uitvoeren(&vec![InstructieUitvoeren::Getal(9), InstructieUitvoeren::Octaal, InstructieUitvoeren::Backspace]);
        assert_eq!(output, 1);
        let output = input.instructies_uitvoeren(&vec![InstructieUitvoeren::Getal(9), InstructieUitvoeren::Delen(2), InstructieUitvoeren::Vermenigvuldigen(9)]);
        assert_eq!(output, 36);
        let output = input.instructies_uitvoeren(&vec![InstructieUitvoeren::Getal(9), InstructieUitvoeren::Octaal, InstructieUitvoeren::Getal(9)]);
        assert_eq!(output, 119);
        let output = input.instructies_uitvoeren(&vec![InstructieUitvoeren::Getal(9), InstructieUitvoeren::Octaal]);
        assert_eq!(output, 11);
        let output = input.instructies_uitvoeren(&vec![InstructieUitvoeren::Getal(9), InstructieUitvoeren::Vermenigvuldigen(9), InstructieUitvoeren::Vervangen(1, 9)]);
        assert_eq!(output, 89);
    }
}
