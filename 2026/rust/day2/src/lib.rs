pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

use std::collections::{HashMap, btree_map::Range};
pub fn taak1(input: &Vec<u32>, aantaldingen: i8) -> [i32;3]{
    let mut output: [i32;3] = [0, 0, 0];
    let mut id: HashMap<&u32> = HashMap::new();
    for number in input {
        let count = id.entry(number).or_insert(0);
        *count += 1;
    }
    for id in id {
        for i in 0..3 {
            if id.1 > output[i] {
                output[i] = id.1;
                break;
            }
        }
    }
    output
}

pub fn multiply_list(input: &Vec<u32>) -> u32 {
    let mut ans = 1;
    for n in input.iter() {
        ans *= n;
    }
    ans
}
#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    #[test]
    fn test_taak1() {
        let input = [57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43,43, 76];
        let verwachte_output = [76, 57, 43];
        let output = taak1(Vec(input), 3);
        for verwachte_output in verwachte_output{
            assert!(output.contains(&verwachte_output));
        }
        let input = multiply_list(Vec(output));
        assert_eq!(input, 186276);
    }
}
