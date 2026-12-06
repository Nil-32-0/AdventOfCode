mod read_file;
mod day_one;
mod day_two;
mod day_three;
mod day_four;
mod day_five;
mod day_six;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let day = &args[1];
    let part_two = &args[2];

    match (*day).as_str() {
        "1" => day_one::dayone::day_one(part_two),
        "2" => day_two::daytwo::day_two(part_two),
        "3" => day_three::daythree::day_three(part_two),
        "4" => day_four::dayfour::day_four(part_two),
        "5" => day_five::dayfive::day_five(part_two),
        "6" => day_six::daysix::day_six(part_two),
        _ => println!("Invalid day {day}")
    };
}
