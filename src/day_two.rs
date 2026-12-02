pub mod daytwo {
    use crate::read_file::read_file;

    pub fn day_two(part_two: &String) {
        if part_two != "Y" {
            day_two_part_one();
        } else {
            day_two_part_two();
        }
    }

    fn day_two_part_one() {
        let seq = "roygbv";
        let input: String = read_file("dataSrc/dayTwo.txt");
        let mut cur_station = 'r';
        let mut dist: i32 = 0;
        for chr in input.chars() {
            let start_index = seq.find(cur_station).unwrap();
            let end_index: usize = seq.find(chr).unwrap();
            if start_index == end_index  {
                dist += 6;
            }
            else if start_index < end_index  {
                dist += (end_index - start_index) as i32;
            } else {
                dist += 6 - (start_index - end_index) as i32;
            }
            cur_station = chr;
        }

        println!("Distance: {dist}")
    }

    fn day_two_part_two() {

    }
}