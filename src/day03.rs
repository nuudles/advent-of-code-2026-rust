use std::collections::{BTreeMap, BTreeSet};

use itertools::Itertools;
use pathfinding::num_traits::ToPrimitive;

use crate::point::Point;

pub fn part1(input: String) {
    let mut by_x = BTreeMap::<usize, BTreeSet<usize>>::new();
    let mut by_y = BTreeMap::<usize, BTreeSet<usize>>::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                by_x.entry(x).or_default().insert(y);
                by_y.entry(y).or_default().insert(x);
            }
        }
    }

    let mut squares = 0;
    for (y, set) in by_y.iter() {
        for combination in set.iter().combinations(2) {
            let a = combination[0];
            let b = combination[1];
            let dist = a.abs_diff(*b);
            if let Some(next_row) = by_y.get(&(*y + dist)) {
                if next_row.contains(a) && next_row.contains(b) {
                    squares += 1;
                }
            }
        }
    }
    println!("{}", squares);
}

pub fn part2(input: String) {
    let mut trees = BTreeSet::<Point<i64>>::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert(Point {
                    x: x.to_i64().unwrap_or_default(),
                    y: y.to_i64().unwrap_or_default(),
                });
            }
        }
    }

    let mut squares = BTreeSet::<BTreeSet<Point<i64>>>::new();
    for combination in trees.iter().combinations(2) {
        let (a, b) = (combination[0], combination[1]);
        let (dx, dy) = (a.x - b.x, a.y - b.y);
        let c = Point {
            x: a.x + dy,
            y: a.y - dx,
        };
        let d = Point {
            x: b.x + dy,
            y: b.y - dx,
        };
        if trees.contains(&c) && trees.contains(&d) {
            squares.insert(BTreeSet::from([*a, *b, c, d]));
        }
    }

    println!("{}", squares.len());
}
