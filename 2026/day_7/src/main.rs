//////////////////////////////////////////////////
/// Advent of Code 2026
/// Day 7
/// Wrote on: 2026-12-07
/// Last modified: 2026-12-08
/// Written in: Rust
/// https://adventofcode.com/2026/day/7
//////////////////////////////////////////////////
use std::{collections::HashMap, fs, io::Write, println};

fn main() {
    // Read the input
    let contents: String =
        fs::read_to_string("input.txt").expect("Should be able to read the input file");
    let lines = contents.lines();

    // Parse input
    let mut found_locs: HashMap<&str, (i32, i32)> = HashMap::new();
    let mut search_locs: HashMap<&str, &str> = HashMap::new();
    for line in lines {
        let split: Vec<&str> = line.split(" is ").collect();
        let identifier = split[0];
        let location_info = split[1];

        // Parse based on location info
        parse_loc(identifier, location_info, &mut found_locs, &mut search_locs)
    }

    // Loop over search_locs until empty
    let mut loop_n = 0;
    while loop_n < 1000 {
        loop_n += 1;
        for (identifier, info) in search_locs.clone() {
            parse_loc(identifier, info, &mut found_locs, &mut search_locs)
        }
    }

    // Get the location
    let result_1 = found_locs.get("SHOVEL").unwrap();
    // let result_2 = found_locs.get("X").unwrap();

    // Result 2 requires Gaussian elimination / using fractions to solve.
    // Don't want to actually implement that right now.

    // Write the result
    println!("Result 1: {:?}", result_1);
    // println!("Result 1: {:?}\nResult 2: {:?}", result_1, result_2);
    let mut file = fs::File::create("output").expect("Should be able to create output file");
    write!(&mut file, "").expect("Should be able to write to output file");
}

fn parse_loc<'a, 'b>(
    identifier: &'a str,
    location_info: &'a str,
    found_locs: &mut HashMap<&'a str, (i32, i32)>,
    search_locs: &mut HashMap<&'a str, &'a str>,
) {
    if location_info.starts_with("at ") {
        let coords_str = location_info.replace("at ", "");
        let coords_split: Vec<&str> = coords_str.split(",").collect();
        found_locs.insert(
            identifier,
            (
                coords_split[0].parse::<i32>().unwrap(),
                coords_split[1].parse::<i32>().unwrap(),
            ),
        );
    } else if location_info.starts_with("between ") {
        let between_str = location_info.replace("between ", "");
        let between_split: Vec<&str> = between_str.split(" and ").collect();

        let first = found_locs.get(&between_split[0]);
        let second = found_locs.get(&between_split[1]);

        if first.is_some() && second.is_some() {
            let (x1, y1) = first.unwrap();
            let (x2, y2) = second.unwrap();
            let new_pos = ((x1 + x2) / 2, (y1 + y2) / 2);
            found_locs.insert(identifier, new_pos);

            if search_locs.get(identifier).is_some() {
                search_locs.remove(identifier);
            }
        } else {
            search_locs.insert(identifier, location_info);
        }
    } else {
        let split: Vec<&str> = location_info.split(" from ").collect();
        let diff = split[0];
        let from = split[1];

        let from_loc = found_locs.get(from);
        if from_loc.is_some() {
            let diff_xy: Vec<&str> = diff.split(",").collect();
            let x_sign = diff_xy[0].chars().nth(0).unwrap();
            let mut x_diff = diff_xy[0].replace(x_sign, "").parse::<i32>().unwrap();
            if x_sign == '-' {
                x_diff *= -1;
            }

            let y_sign = diff_xy[1].chars().nth(0).unwrap();
            let mut y_diff = diff_xy[1].replace(y_sign, "").parse::<i32>().unwrap();
            if y_sign == '-' {
                y_diff *= -1;
            }

            let (from_x, from_y) = from_loc.unwrap();
            let new_pos = (from_x + x_diff, from_y + y_diff);
            found_locs.insert(identifier, new_pos);

            if search_locs.get(identifier).is_some() {
                search_locs.remove(identifier);
            }
        } else {
            search_locs.insert(identifier, location_info);
        }
    }
}
