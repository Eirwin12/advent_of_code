use std::{collections::HashMap, println};
pub fn taak1(input: &Vec<u32>, aantaldingen: usize) -> Vec<u32>{
    let mut output: Vec<(u32, u32)> = vec![(0, 0);aantaldingen];
    let mut id: HashMap<&u32,u32> = HashMap::new();
    for number in input {
        let count = id.entry(number).or_insert(0);
        *count += 1;
    }
    let mut index = 0;
    for id in &id {
        //index wijst altijd naar de kleinste waarde dat nu opgeslagen is. 
        if *id.1 > output[index].1 {
            output[index].0 = **id.0;
            output[index].1 = *id.1;
            for i in 0..3 {
                if output[i].1 <output[index].1 {
                    index = i;
                }
            }
        }
    }
    println!("{:?}", &id);
    println!("{:?}", &output);
    return vec![output[0].0, output[1].0, output[2].0];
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
    use std::{assert_eq, println};

use super::*;

    #[test]
    fn test_taak1() {
        let input =vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43,43, 76];
        let verwachte_output = [76, 57, 43];
        let output = taak1(&input, 3);
        println!("{:?}", output);
        for verwachte_output in verwachte_output{
            assert!(output.contains(&verwachte_output));
        }
        let input = multiply_list(&output);
        assert_eq!(input, 186276);
    }

    #[test]
    fn test_mult() {
        let input =vec![57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43,43, 76];
        let output = taak1(&input, 3);
        let input = multiply_list(&output);
        assert_eq!(input, 186276);

    }
}
