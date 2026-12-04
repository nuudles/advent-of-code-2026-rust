use std::collections::HashSet;

use itertools::Itertools;

use crate::selfprint::SelfPrint;

fn min_instructions(barcode: &str) -> usize {
    let mut min = 1;
    let characters = barcode.chars().collect_vec();

    loop {
        let mut matches = vec![HashSet::new(); min];
        for window in characters.chunks(min) {
            for (i, c) in window.iter().enumerate() {
                if *c != '?' {
                    matches[i].insert(*c);
                }
            }
        }
        if matches.iter().all(|m| m.len() <= 1) {
            break;
        }
        min += 1;
    }

    min
}

pub fn part1(input: String) {
    input.lines().map(min_instructions).sum::<usize>().print();
}

pub fn part2(input: String) {
    let barcode = input.chars().filter(|c| *c != '\n').collect::<String>();
    println!("{}", min_instructions(&barcode));
}
