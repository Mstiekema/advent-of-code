//////////////////////////////////////////////////
/// Advent of Code 2026
/// Day 8
/// Wrote on: 2026-12-08
/// Last modified: 2026-12-08
/// Written in: Rust
/// https://adventofcode.com/2026/day/8
//////////////////////////////////////////////////
use std::{fs, io::Write, println};

fn main() {
    // Read and parse the input
    const PART_2: bool = true;
    let contents: String =
        fs::read_to_string("input.txt").expect("Should be able to read the input file");
    let lines: Vec<&str> = contents.lines().collect();
    let seed: &str = lines[0].split(": ").collect::<Vec<&str>>()[1];
    let start: usize = lines[1].split(": ").collect::<Vec<&str>>()[1]
        .parse()
        .unwrap();
    let length: usize = lines[2].split(": ").collect::<Vec<&str>>()[1]
        .parse()
        .unwrap();

    // Set start index
    let mut start_index = start;
    if PART_2 {
        start_index += 100000000000000;
    }

    // Keep looping until minimum length reached
    let mut password_phrase = seed.to_string();
    let mut loop_index = 0;
    while password_phrase.len() < start_index + length {
        // Copy and append substring
        let copy_len = loop_index + 1;
        let copy_str = &password_phrase[loop_index..loop_index + copy_len];
        let copy_rev_str = &copy_str.chars().rev().collect::<String>();
        password_phrase = format!("{}{}", password_phrase, copy_rev_str);

        // Increase index for next run
        loop_index += 1;
    }

    // Get the result
    let result = &password_phrase[start_index - 1..start_index - 1 + length];

    // Write the result
    println!("{}\nResult: {}", password_phrase, result);
    let mut file = fs::File::create("output").expect("Should be able to create output file");
    write!(&mut file, "{}", result).expect("Should be able to write to output file");
}
