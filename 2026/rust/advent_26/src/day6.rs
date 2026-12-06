use std::fs;

pub fn get_input(path: &str) -> String {
    fs::read_to_string(path).expect("file does not exist")
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_read_txt() {
        let output = get_input("../testInputDay2.txt");//een aanmaken
        assert_eq!(output, "vvvvvv");
        //dit is eerder getest, maar test het wel nogmaals
        let output = taak1(&output);
        assert_eq!(output, 35);
    }
}
