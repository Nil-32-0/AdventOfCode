pub mod dayfour {
    use crate::read_file::read_file;

    pub fn day_four(part_two: &String) {
        if part_two != "Y" {
            day_four_part_one();
        } else {
            day_four_part_two();
        }
    }

    fn day_four_part_one() {
        let input: String = read_file("dataSrc/dayFour.txt");

        let mut total: i32 = 0;
        for line in input.split("\n") {
            let mut repeats: bool = true;
            let sequences: Vec<char> = line.chars().collect();
            for i in 1..sequences.len() {
                repeats = true;
                let chunks: Vec<&[char]> = sequences.chunks(i).collect();
                for (index, first_chunk) in chunks.iter().enumerate() {
                    for remaining_chunk in chunks[(index+1)..].iter() {
                        if !seq_match(*first_chunk, *remaining_chunk) {
                            repeats = false;
                            break;
                        }
                    }
                    if !repeats {
                        break;
                    }
                }
                if repeats {
                    total += i as i32;
                    break;
                }
            }
            if !repeats {
                total += line.len() as i32;
            }
        }

        println!("Instructions: {total}");
    }

    fn seq_match(seq_a: &[char], seq_b: &[char]) -> bool {
        // Seq b may be shorter than seq a, so use it to parse
        for (index, chr )in seq_b.iter().enumerate() {
            if !(seq_a[index] == *chr || seq_a[index] == '?' || *chr == '?') {
                return false;
            }
        }
        true
    }

    fn day_four_part_two() {
        let line: String = read_file("dataSrc/dayFour.txt").replace("\n", "");
        
        let mut repeats: bool = true;
        let sequences: Vec<char> = line.chars().collect();
        for i in 1..sequences.len() {
            repeats = true;
            let chunks: Vec<&[char]> = sequences.chunks(i).collect();
            for (index, first_chunk) in chunks.iter().enumerate() {
                for remaining_chunk in chunks[(index+1)..].iter() {
                    if !seq_match(*first_chunk, *remaining_chunk) {
                        repeats = false;
                        break;
                    }
                }
                if !repeats {
                    break;
                }
            }
            if repeats {
                println!("Instructions: {i}");
                return;
            }
        }
        if !repeats {
            let val: usize = line.len();
            println!("Instructions: {val}");
        }
    }
}