use std::collections::HashSet;

use itertools::Itertools;
use pathfinding::directed::dijkstra::dijkstra;

use crate::{point::Point, selfprint::SelfPrint};

pub fn part1(input: String) {
    input
        .split("\n\n")
        .map(|region| {
            let mut crystals = HashSet::new();
            let mut robots = vec![];
            let mut shelters = HashSet::new();
            for (y, line) in region.lines().enumerate() {
                for (x, c) in line.chars().enumerate() {
                    if c == '@' {
                        robots.push(Point { x, y });
                    } else if c == '#' {
                        crystals.insert(Point { x, y });
                    } else if c == 'S' {
                        shelters.insert(Point { x, y });
                    }
                }
            }

            robots
                .iter()
                .map(|start| {
                    let min = dijkstra(
                        start,
                        |r| {
                            r.neighbors()
                                .iter()
                                .filter(|n| !crystals.contains(*n))
                                .map(|p| (*p, 1))
                                .collect_vec()
                        },
                        |r| shelters.contains(r),
                    )
                    .expect("Path not found");
                    min.1
                })
                .sum::<u64>()
        })
        .product::<u64>()
        .print();
}

pub fn part2(input: String) {
    input
        .split("\n\n")
        .map(|region| {
            let mut crystals = HashSet::new();
            let mut robots = vec![];
            let mut shelters = HashSet::new();
            for (y, line) in region.lines().enumerate() {
                for (x, c) in line.chars().enumerate() {
                    if c == '@' {
                        robots.push(Point { x, y });
                    } else if c == '#' {
                        crystals.insert(Point { x, y });
                    } else if c == 'S' {
                        shelters.insert(Point { x, y });
                    }
                }
            }

            let min = dijkstra(
                &robots,
                |r| {
                    [
                        (
                            r.iter()
                                .map(|p| {
                                    let right = p.right();
                                    if !crystals.contains(&right) {
                                        right
                                    } else {
                                        *p
                                    }
                                })
                                .collect_vec(),
                            1,
                        ),
                        (
                            r.iter()
                                .map(|p| {
                                    let left = p.left();
                                    if !crystals.contains(&left) { left } else { *p }
                                })
                                .collect_vec(),
                            1,
                        ),
                        (
                            r.iter()
                                .map(|p| {
                                    let up = p.up();
                                    if !crystals.contains(&up) { up } else { *p }
                                })
                                .collect_vec(),
                            1,
                        ),
                        (
                            r.iter()
                                .map(|p| {
                                    let down = p.down();
                                    if !crystals.contains(&down) { down } else { *p }
                                })
                                .collect_vec(),
                            1,
                        ),
                    ]
                },
                |r| r.iter().all(|p| shelters.contains(p)),
            )
            .expect("Path not found");
            min.1
        })
        .product::<u64>()
        .print();
}
