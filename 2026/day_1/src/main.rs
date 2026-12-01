//////////////////////////////////////////////////
/// Advent of Code 2026
/// Day 1
/// Wrote on: 2026-12-01
/// Last modified: 2026-12-01
/// Written in: Rust
/// https://adventofcode.com/2026/day/1
//////////////////////////////////////////////////
use std::collections::HashMap;
use std::{fs, io::Write};

fn main() {
    // Read the input
    let contents: String =
        fs::read_to_string("input.txt").expect("Should be able to read the input file");

    // Split each line and loop over it
    let ids = contents.trim().split("\n");
    let mut id_map = HashMap::new();
    for id in ids {
        id_map
            .entry(id)
            .and_modify(|id_entry| *id_entry += 1)
            .or_insert(1);
    }

    // Loop over the hashmap to find the highest & lowest values - do it 3 times because I'm lazy
    let mut multiplied_id_high = 1;
    let mut check_high = id_map.clone();
    for _ in [0, 1, 2] {
        // Fetch the highest number
        let highest = &check_high
            .iter()
            .max_by(|a, b| a.1.cmp(&b.1))
            .map(|(k, _v)| k)
            .expect("Unable to find highest value in check_high");
        let highest_n = highest
            .parse::<i32>()
            .expect("Unable to parse highest check_high value as int");

        // Update highest
        multiplied_id_high = multiplied_id_high * highest_n;
        check_high.remove(**highest);
    }

    let mut multiplied_id_low = 1;
    let mut check_low = id_map.clone();
    for _ in [0, 1, 2] {
        // Fetch the lowest number
        let lowest = &check_low
            .iter()
            .min_by(|a, b| a.1.cmp(b.1))
            .map(|(k, _v)| k)
            .expect("Unable to find lowest value in check_low");
        let lowest_n = lowest
            .parse::<i32>()
            .expect("Unable to parse lowest check_low value as int");

        // Update lowest
        multiplied_id_low = multiplied_id_low * lowest_n;
        check_low.remove(**lowest);
    }

    // Write the result
    let multiplied_id_low_str = multiplied_id_low.to_string();
    let multiplied_id_high_str = multiplied_id_high.to_string();
    println!(
        "Highest: {}\nLowest: {}",
        multiplied_id_high_str, multiplied_id_low_str
    );
    let mut file = fs::File::create("output").expect("Should be able to create output file");
    write!(
        &mut file,
        "Highest: {}\nLowest: {}",
        multiplied_id_high_str, multiplied_id_low_str
    )
    .expect("Should be able to write to output file");
}
