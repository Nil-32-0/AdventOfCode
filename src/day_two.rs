pub mod daytwo {
    use std::collections::HashMap;

use crate::read_file::read_file;

    pub fn day_two(part_two: &String) {
        if part_two != "Y" {
            day_two_part_one();
        } else {
            day_two_part_two();
        }
    }

    fn day_two_part_one() {
        let input: String = read_file("dataSrc/dayTwo.txt");
        let mut cur_station = 'r';
        let mut dist: i32 = 0;
        for chr in input.chars() {
            dist += distance(cur_station, chr);
            cur_station = chr;
        }

        println!("Distance: {dist}")
    }

    fn day_two_part_two() {
        let input: String = read_file("dataSrc/dayTwo.txt");

        let mut counts: HashMap<char, i32> = HashMap::new();
        for chr in input.chars() {
            counts.insert(chr, counts.get(&chr).or(Some(&0)).unwrap() + 1);
        }
        let mut cur_station = 'r';
        let mut instr_list: Vec<char> = Vec::new();
        while counts.keys().len() > 0 {
            let seq= "roygbv";
            let mut lead_station = seq.chars().collect::<Vec<char>>()[(seq.find(cur_station).unwrap() + 1) % seq.len()];
            for i in "roygbv".chars() {
                if counts.contains_key(&i) && distance(cur_station, i) > distance(cur_station, lead_station) {
                    lead_station = i;
                }
            }
            instr_list.append(&mut [lead_station].repeat(counts.remove(&lead_station).unwrap() as usize));
            cur_station = lead_station;
        }

        cur_station = 'r';
        let mut dist = 0;
        for chr in instr_list {
            dist += distance(cur_station, chr);
            cur_station = chr;
        }

        println!("Distance: {dist}")
    }

    fn distance(a: char, b: char) -> i32 {
        let seq = "roygbv";
        let start_index = seq.find(a).unwrap();
        let end_index: usize = seq.find(b).unwrap();
        if start_index == end_index {
            return 6;
        }
        else if start_index < end_index  {
            return (end_index - start_index) as i32;
        } else {
            return 6 - (start_index - end_index) as i32;
        }
    }
}