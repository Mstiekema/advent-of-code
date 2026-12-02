//////////////////////////////////////////////////
/// Advent of Code 2026
/// Day 2
/// Wrote on: 2026-12-02
/// Last modified: 2026-12-02
/// Written in: Rust
/// https://adventofcode.com/2026/day/2
//////////////////////////////////////////////////
use std::{fs, io::Write};

fn main() {
    // Read the input
    let contents = fs::read_to_string("input.txt").expect("Should be able to read the input file");

    let base: &str = "roygbv";
    let mut current_step = 'r';
    let mut dist = 0;

    // Loop over each character of input and traverse the base
    for instruction in contents.trim().chars() {
        // Find current indexes
        let curr_index = base
            .find(current_step)
            .expect("Unable to find current character") as i32;
        let next_index = base
            .find(instruction)
            .expect("Unable to find instruction character") as i32;

        // Get distance between and increase global distance
        let mut curr_dist = next_index - curr_index;
        if curr_dist < 0 {
            // Loop around
            curr_dist = 6 + curr_dist
        } else if curr_dist == 0 {
            // Same instruction, so just set it to next instance
            curr_dist = 6
        }
        dist += curr_dist;

        // Set the step
        current_step = instruction;
    }

    // For reverse I am going to be lazy, just count
    let mut curr_rev_dist = 6;
    let mut rev_dist = 0;
    for next_char in "rvbgyo".chars() {
        if contents.contains(next_char) {
            let occurences = contents.matches(next_char).count();
            rev_dist += (occurences - 1) * 6;

            rev_dist += curr_rev_dist;
            curr_rev_dist = 5;
        } else {
            curr_rev_dist -= 1
        }
    }

    // Write the result
    println!("Result: {} | Reverse: {}", dist, rev_dist);
    let mut file = fs::File::create("output").expect("Should be able to create output file");
    write!(&mut file, "{}\n{}", dist, rev_dist).expect("Should be able to write to output file");
}
