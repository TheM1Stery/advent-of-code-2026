use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

use crate::{Part, Solution};

pub struct DayOne;

impl Solution for DayOne {
    fn solve(&self, part: Part) -> String {
        match part {
            Part::One => day_one(),
            Part::Two => day_two(),
        }
    }
}

// this is so naive but I don't care
fn day_one() -> String {
    let mut map: HashMap<u32, u32> = HashMap::new();
    process_input(|line| {
        let a = line.parse::<u32>().expect("couldn't parse to integer");

        map.entry(a).and_modify(|e| *e += 1).or_insert(1);
    });

    let mut collected = map.iter().collect::<Vec<_>>();

    collected.sort_by(|a, b| b.1.cmp(a.1));

    collected
        .iter()
        .take(3)
        .map(|(a, _)| *a)
        .product::<u32>()
        .to_string()
}

// same as day two but sort in asc
fn day_two() -> String {
    let mut map: HashMap<u32, u32> = HashMap::new();
    process_input(|line| {
        let a = line.parse::<u32>().expect("couldn't parse to integer");

        map.entry(a).and_modify(|e| *e += 1).or_insert(1);
    });

    let mut collected = map.iter().collect::<Vec<_>>();

    collected.sort_by(|a, b| a.1.cmp(b.1));

    collected
        .iter()
        .take(3)
        .map(|(a, _)| *a)
        .product::<u32>()
        .to_string()
}

fn process_input<F: FnMut(&str)>(mut line_callback: F) {
    // we're gonna assume the structure here, I'm super lazy to make this configurable
    let file = File::open("inputs/day1.txt").expect("couldn't open file from inputs/day1.txt");

    let mut reader = BufReader::new(file);

    let mut buf = String::new();

    while reader.read_line(&mut buf).is_ok_and(|l| l != 0) {
        let trimmed = buf.trim();
        line_callback(trimmed);
        buf.clear();
    }
}
