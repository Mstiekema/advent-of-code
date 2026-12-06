//////////////////////////////////////////////////
/// Advent of Code 2026
/// Day 3
/// Wrote on: 2026-12-05
/// Last modified: 2026-12-06
/// Written in: Rust
/// https://adventofcode.com/2026/day/3
//////////////////////////////////////////////////
use std::{cmp::min, fs, io::Write, println};

fn main() {
    // Read the input
    let contents: String =
        fs::read_to_string("input.txt").expect("Should be able to read the input file");

    // Parse input into 2d array
    let line_arr: Vec<&str> = contents.trim().lines().collect();
    let box_len = line_arr.len();
    let mut char_arr_2d: Vec<Vec<char>> = vec![vec!['#'; box_len]; box_len];
    for (index, line) in line_arr.iter().enumerate() {
        char_arr_2d[index] = line.chars().collect();
    }

    // Loop over 2d array
    let mut box_count = 0;
    for (ri, row) in char_arr_2d.iter().enumerate() {
        for (ci, item) in row.iter().enumerate() {
            // Skip the edges
            if ci == box_len - 1 || ri == box_len - 1 {
                continue;
            }

            if *item == '#' {
                // Check each box end
                let min_size_check = min(ci, ri);
                let to_count: Vec<usize> = (0..box_len - min_size_check).collect();

                for check_index in to_count {
                    if check_index == 0
                        || ci + check_index >= box_len
                        || ri + check_index >= box_len
                    {
                        continue;
                    }

                    if char_arr_2d[ri][ci + check_index] == '#'
                        && char_arr_2d[ri + check_index][ci] == '#'
                        && char_arr_2d[ri + check_index][ci + check_index] == '#'
                    {
                        box_count += 1;
                    }
                }
            }
        }
    }

    // Write the result
    println!("Result: {}", box_count);
    let mut file = fs::File::create("output").expect("Should be able to create output file");
    write!(&mut file, "").expect("Should be able to write to output file");
}
