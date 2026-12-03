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

    static SEQ: &str = "roygbv";

    fn day_two_part_two() {
        let input: String = read_file("dataSrc/dayTwo.txt");

        let mut counts: HashMap<char, i32> = HashMap::new();
        for chr in input.chars() {
            counts.insert(chr, counts.get(&chr).or(Some(&0)).unwrap() + 1);
        }
        let mut cur_station = 'r';
        let mut dist = 0;

        let mut mseq: Vec<char> = SEQ.chars().collect(); // Use a modified sequence where the starting station is the last one
        mseq.remove(0);
        mseq.push(cur_station);
        mseq.reverse();

        for i in mseq.iter() {
            dist += counts.get(i).or(Some(&0)).unwrap() * mseq.len() as i32;
            if *counts.get(i).or(Some(&0)).unwrap() != 0 {
                dist -= mseq.len() as i32 - distance(cur_station, *i);
            }
            if counts.contains_key(i) {
                cur_station = *i;
            }
        }

        println!("Distance: {dist}");
    }

    fn distance(a: char, b: char) -> i32 {
        let start_index = SEQ.find(a).unwrap();
        let end_index: usize = SEQ.find(b).unwrap();
        if start_index == end_index {
            return SEQ.len() as i32;
        }
        else if start_index < end_index  {
            return (end_index - start_index) as i32;
        } else {
            return (SEQ.len() - (start_index - end_index)) as i32;
        }
    }
}