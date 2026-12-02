mod read_file;
mod day_one;

use std::env;
pub use crate::day_one::dayone;

fn main() {
    let args: Vec<String> = env::args().collect();
    let day = &args[1];
    let part_two = &args[2];

    match (*day).as_str() {
        "1" => dayone::day_one(part_two),
        _ => println!("Invalid day {day}")
    };
}
