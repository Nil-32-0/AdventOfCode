use std::fs;

pub fn read_file(filename: &str) -> String {
    let contents = fs::read_to_string(filename).expect("Invalid file read!");
    return contents;
}