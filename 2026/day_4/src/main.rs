//////////////////////////////////////////////////
/// Advent of Code 2026
/// Day 4
/// Wrote on: 2026-12-06
/// Last modified: 2026-12-06
/// Written in: Rust
/// https://adventofcode.com/2026/day/4
//////////////////////////////////////////////////
use itertools::Itertools;
use std::{collections::HashMap, fs, io::Write, println};

fn main() {
    // Read the input
    let contents: String =
        fs::read_to_string("input2.txt").expect("Should be able to read the input file");
    let mut lines = contents.trim().lines();
    const PART_2: bool = true;

    let mut instructions = 0;
    if PART_2 {
        instructions = check_line(lines.join("").as_str(), true);
    } else {
        // Loop and get total instructions
        for line in lines {
            instructions += check_line(line, false);
        }
    }

    // Write the result
    println!("Result: {}", instructions);
    let mut file = fs::File::create("output").expect("Should be able to create output file");
    write!(&mut file, "").expect("Should be able to write to output file");
}

fn check_valid(org: &str, check: &String) -> bool {
    for (index, org_char) in org.chars().enumerate() {
        let check_index = index % check.len();
        if org_char == '?' || org_char == check.chars().nth(check_index).unwrap() {
            // Do nothing
        } else {
            return false;
        }
    }
    return true;
}

fn check_line(line: &str, part_2: bool) -> usize {
    // Set output
    let mut instructions = 0;

    // Initial cleanup / catch simple cases
    let total_count = line.len();
    let found_chars = line.replace('?', "");
    let mut char_count: HashMap<char, i32> = HashMap::from([
        ('?', 0),
        ('r', 0),
        ('o', 0),
        ('y', 0),
        ('g', 0),
        ('b', 0),
        ('v', 0),
    ]);

    for char in line.chars() {
        char_count.entry(char).and_modify(|val| *val += 1);
    }

    let mut unique_chars: Vec<char> = vec![];
    for (key, val) in &char_count {
        if *val > 0 && *key != '?' {
            unique_chars.extend([key]);
        }
    }

    // Single instruction with only ?
    if &(total_count as i32) == char_count.get(&'?').unwrap() {
        instructions = 1;
    // Single instruction with single unique char
    } else if unique_chars.len() == 1 {
        instructions = 1;
    // Otherwise just bruteforce
    } else {
        let max_check = if part_2 { line.len() } else { 8 };
        let to_check = (unique_chars.len()..=max_check).flat_map(|n| {
            std::iter::repeat(found_chars.chars().into_iter())
                .take(n as usize)
                .multi_cartesian_product()
        });

        for perm in to_check {
            let check_str: String = perm.iter().collect();
            let perm_len = &check_str.as_str().len();
            if check_valid(line, &check_str) {
                instructions = *perm_len;
                break;
            }
        }
    }

    return instructions;
}

// 1: 7754
