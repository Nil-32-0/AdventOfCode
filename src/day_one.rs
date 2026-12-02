pub mod dayone {
    use std::collections::HashMap;

use crate::read_file::read_file;

    pub fn day_one(part_two: &String) {
        if *part_two != "Y" {
            day_one_part_one();
        } else {
            day_one_part_two();
        }
    }

    fn day_one_part_one() {
        let mut counts: HashMap<&str, i32> = HashMap::new();
        let input: String = read_file("dataSrc/dayOne.txt");
        for line in input.split("\n") {
            counts.insert(line, counts.get(line).or(Some(&0)).unwrap() + 1);
        }

        let mut count_vec: Vec<(&&str, &i32)> = counts.iter().collect();
        count_vec.sort_by(|a, b| b.1.cmp(a.1)); 
        
        let product: i32 = count_vec[0].0.parse::<i32>().unwrap() * count_vec[1].0.parse::<i32>().unwrap() * count_vec[2].0.parse::<i32>().unwrap();
        println!("Product: {product}");
    }

    fn day_one_part_two() {
        
    }
}