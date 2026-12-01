use itertools::Itertools;

use crate::selfprint::SelfPrint;

pub fn part1(input: String) {
    input
        .lines()
        .counts()
        .iter()
        .sorted_by_key(|(_, c)| *c)
        .rev()
        .take(3)
        .flat_map(|(s, _)| s.parse::<u64>())
        .product::<u64>()
        .print();
}

pub fn part2(input: String) {
    input
        .lines()
        .counts()
        .iter()
        .sorted_by_key(|(_, c)| *c)
        .take(3)
        .flat_map(|(s, _)| s.parse::<u64>())
        .product::<u64>()
        .print();
}
