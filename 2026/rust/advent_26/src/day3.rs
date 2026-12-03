use std::fs;

//een vector van vectors om een 2d map te maken
pub fn get_input(path: &str) -> Vec<&str> {
    let contents = fs::read_to_string(path).expect("file does not exist");
    let mut output = Vec::new();
    for lines in contents.lines() {
        output.push(lines);
    }
    output
}

pub fn taak1(input: Vec<&str>) -> u32{
    let mut aantal_vierkanten = 0;
    //loop door de hele vector (behalve de laatste lijn)
    //laatste lijn is niet nodig, omdat een vierkant kan niet gemaakt worden op het laatste lijn (alleen twee hoeken)
    for i in 0..input.len()-1 {
        let mut hashtag_gezien = false;
        let mut count = 0;
        for character in input[i] {
            if character == '#' && hashtag_gezien{
                //nu checken count lagen laag of de hoeken gevonden kan worden
            }
            else if character == '#' {
                //dit is de eerste # dat we nu hebben gezien
                hashtag_gezien = true;
                count += 1;
            }
            else {
                count += 1;
            }
        }
    }
    aantal_vierkanten
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_read_txt() {
        let output = get_input("../testInputDay3.txt");//een aanmaken
        assert_eq!(output, "vvvvvv");
        //dit is eerder getest, maar test het wel nogmaals
        let output = taak1(&output);
        assert_eq!(output, 35);
    }

    #[test]
    fn test_voorbeeld1_t1() {
        let input = "#...#\n.....\n.....\n.....\n#...#";
        let verwachte_output: u32 = 16;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld2_t1() {
        let input = "roygbv";
        let verwachte_output: u32 = 11;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld3_t1() {
        let input = "vbgyor";
        let verwachte_output: u32 = 30;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld4_t1() {
        let input = "vvvvvv";
        let verwachte_output: u32 = 35;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld5_t1() {
        let input = "#...#\n.....\n.....\n.....\n#...#";
        let verwachte_output: u32 = 16;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld6_t1() {
        let input = "roygbv";
        let verwachte_output: u32 = 11;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld7_t1() {
        let input = "vbgyor";
        let verwachte_output: u32 = 30;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld8_t1() {
        let input = "vvvvvv";
        let verwachte_output: u32 = 35;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld9_t1() {
        let input = "#...#\n.....\n.....\n.....\n#...#";
        let verwachte_output: u32 = 16;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
    #[test]
    fn test_voorbeeld10_t1() {
        let input = "roygbv";
        let verwachte_output: u32 = 11;
        let output = taak1(&input);
        assert_eq!(output, verwachte_output);
    }
}
