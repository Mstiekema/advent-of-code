//////////////////////////////////////////////////
/// Advent of Code 2026
/// Day 5
/// Wrote on: 2026-12-06
/// Last modified: 2026-12-06
/// Written in: Rust
/// https://adventofcode.com/2026/day/5
//////////////////////////////////////////////////
use itertools::Itertools;
use std::{fs, io::Write, println};

fn main() {
    // Read the input
    let contents: String =
        fs::read_to_string("input1.txt").expect("Should be able to read the input file");
    let ops_str = contents.trim().replace("[", "").replace("]", "");
    let ops: Vec<&str> = ops_str.split(" ").collect();

    const PART_2: bool = true;
    let max_check_n = if PART_2 { 10 } else { 4 };
    let to_check = (1..max_check_n).flat_map(|n| {
        std::iter::repeat(&ops)
            .take(n as usize)
            .multi_cartesian_product()
    });

    let mut numbers: Vec<i32> = vec![];
    for op_arr in to_check {
        let mut start_n = 0;
        let mut next_n = 0;

        for op in &op_arr {
            // Its a number
            if op.len() == 1 {
                let n_str = start_n.to_string() + op;
                let n: i32 = n_str.parse::<i32>().unwrap();
                next_n = n;
            // Division
            } else if op.starts_with("/") {
                let n_str = op.replace("/", "");
                let n: i32 = n_str.parse::<i32>().unwrap();
                next_n /= n;
            // Multiplication
            } else if op.starts_with("*") {
                let n_str = op.replace("*", "");
                let n: i32 = n_str.parse::<i32>().unwrap();
                next_n *= n;
            // Convert to octal
            } else if op == &&"oct" {
                let oct_str = format!("{start_n:o}");
                let n: i32 = oct_str.parse::<i32>().unwrap();
                next_n = n;
            // Remove rightmost digit
            } else if op == &&"bksp" {
                let curr_n_str = start_n.to_string();
                if curr_n_str.len() == 1 {
                    next_n = 0
                } else {
                    let n_str = curr_n_str.strip_suffix(|_: char| true).unwrap();
                    next_n = n_str.parse::<i32>().unwrap();
                }
            // Only replacement left
            } else {
                let num_split = op.split("->").collect::<Vec<_>>();
                let from = num_split[0];
                let to = num_split[1];

                let mut n_str = start_n.to_string();
                n_str = n_str.replace(from, to);
                next_n = n_str.parse::<i32>().unwrap();
            }

            if next_n.to_string().len() <= 4 {
                start_n = next_n;
            }
        }

        numbers.extend([start_n]);
    }

    // Get unique numbers and add them to get the result
    let unique_n = numbers.iter().unique();
    let result = unique_n.fold(0, |acc, e| acc + e);

    // Write the result
    println!("Result: {}", result);
    let mut file = fs::File::create("output").expect("Should be able to create output file");
    write!(&mut file, "").expect("Should be able to write to output file");
}

// 593764 -> too low
