pub mod dayfive {
    use std::collections::HashSet;
    use permutator::{Combination, Permutation};
    use crate::read_file::read_file;

    pub fn day_five(part_two: &String) {
        if part_two != "Y" {
            day_five_part_one();
        } else {
            day_five_part_two();
        }
    }

    fn day_five_part_one() {
        let input: String = read_file("dataSrc/dayFive.txt");
        let buttons: Vec<&str> = input.split(" ").flat_map(|x| vec![x, x, x]).collect();
        
        let mut answer: HashSet<i32> = HashSet::new();
        for mut combination in buttons.combination(3) {
            for permutation in combination.permutation() {
                let mut i = 0;
                for button in permutation.iter() {
                    parse_button(button, &mut i);
                }
                answer.insert(i);
            }
        }
        println!("{:?}", answer.iter().sum::<i32>());
    }

    fn day_five_part_two() {

    }

    fn parse_button(button: &str, num: &mut i32) {
        if button == "[bksp]" {
            bksp(num);
        } else if button == "[oct]" {
            oct(num);
        } else if button.contains("->") {
            let first: &str = &button[1..button.find("->").unwrap()];
            let second: &str = &button[button.find("->").unwrap()+2..button.len()-1];
            replace(num, first, second);
        } else if button.starts_with("[/") {
            *num /= button[2..button.len()-1].parse::<i32>().unwrap();
        } else if button.starts_with("[*") {
            *num *= button[2..button.len()-1].parse::<i32>().unwrap();
        } else {
            append(num, button[1..button.len()-1].parse::<i32>().unwrap());
        }
    }

    fn append(num: &mut i32, val: i32) {
        *num = *num * 10 + val;
    }

    fn replace(num: &mut i32, val_a: &str, val_b: &str) {
        let num_rep: &str = &(*num.to_string());
        *num = num_rep.replace(val_a, val_b).parse().unwrap();
    }

    fn oct(num: &mut i32) {
        *num = format!("{num:o}").parse().unwrap();
    }

    fn bksp(num: &mut i32) {
        *num /= 10;
    }
}