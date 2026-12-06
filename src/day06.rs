use std::collections::{HashMap, HashSet};

use itertools::Itertools;

use crate::{parse_nums::parse_nums, point::Point, selfprint::SelfPrint};

pub fn part1(input: String) {
    let mut connections = HashMap::<u64, HashSet<u64>>::new();
    for line in input.lines() {
        let replaced = line.replace('-', "_");
        let mut nums = parse_nums(&replaced);
        let source = nums.next().expect("Source not found");
        for connection in nums {
            connections.entry(source).or_default().insert(connection);
            connections.entry(connection).or_default().insert(source);
        }
    }

    let corners = connections
        .iter()
        .filter(|c| c.1.len() == 2)
        .map(|c| *c.0)
        .collect::<HashSet<_>>();
    let edges = connections
        .iter()
        .filter(|c| c.1.len() == 3)
        .map(|c| *c.0)
        .collect::<HashSet<_>>();

    assert!(corners.len() == 4, "Should be 4 corners!");

    // Find center on each edge
    let mut current = corners
        .iter()
        .map(|c| connections.get(c).expect("Corner not found?!").clone())
        .collect_vec();

    let mut visited = current.iter().flatten().copied().collect::<HashSet<_>>();
    visited.extend(corners);

    while current
        .iter()
        .fold(HashSet::<u64>::new(), |mut all, edges| {
            all.extend(edges);
            all
        })
        .len()
        != 4
    {
        current = current
            .iter()
            .map(|connection| {
                let next = connection
                    .iter()
                    .flat_map(|e| connections.get(e).expect("Edge not found"))
                    .filter(|e| edges.contains(e) && !visited.contains(e))
                    .copied()
                    .collect::<HashSet<_>>();
                next
            })
            .collect();

        for n in current.iter().flatten() {
            visited.insert(*n);
        }
    }

    // Now go into the inner part of the square from each of the 4 edge centers until the first time they all meet

    current = current
        .iter()
        .flatten()
        .sorted()
        .dedup()
        .map(|c| HashSet::from([*c]))
        .collect();

    assert!(current.len() == 4, "There should be 4 edge centers!");

    while !current
        .iter()
        .flatten()
        .counts()
        .iter()
        .any(|(_, count)| *count == 4)
    {
        current = current
            .iter()
            .map(|connection| {
                let next = connection
                    .iter()
                    .flat_map(|n| connections.get(n).expect("Edge not found"))
                    .filter(|n| !visited.contains(n))
                    .copied()
                    .collect::<HashSet<_>>();
                next
            })
            .collect();
        for n in current.iter().flatten() {
            visited.insert(*n);
        }
    }

    current
        .iter()
        .flatten()
        .counts()
        .iter()
        .filter_map(|(n, count)| if *count == 4 { Some(**n) } else { None })
        .next()
        .expect("Node with count 4 not found")
        .print();
}

pub fn part2(input: String) {
    let mut connections = HashMap::<u64, HashSet<u64>>::new();
    for line in input.lines() {
        let replaced = line.replace('-', "_");
        let mut nums = parse_nums(&replaced);
        let source = nums.next().expect("Source not found");
        for connection in nums {
            connections.entry(source).or_default().insert(connection);
            connections.entry(connection).or_default().insert(source);
        }
    }

    let corners = connections
        .iter()
        .filter(|c| c.1.len() == 2)
        .map(|c| *c.0)
        .collect::<HashSet<_>>();
    let edges = connections
        .iter()
        .filter(|c| c.1.len() == 3)
        .map(|c| *c.0)
        .collect::<HashSet<_>>();

    let mut by_id = HashMap::<u64, Point<i64>>::new();
    let mut by_coordinate = HashMap::<Point<i64>, u64>::new();

    let start = *corners.iter().next().expect("First corner not found");
    by_id.insert(start, Point { x: 0, y: 0 });

    let mut next_coordinate = 1;
    let mut current = connections
        .get(&start)
        .expect("Starting connections not found?")
        .iter()
        .copied()
        .collect_vec();

    // Pick a corner, then determine coordinates for the adjacent edges until another corner is hit
    loop {
        by_id.insert(
            current[0],
            Point {
                x: next_coordinate,
                y: 0,
            },
        );
        by_id.insert(
            current[1],
            Point {
                x: 0,
                y: next_coordinate,
            },
        );

        next_coordinate += 1;

        current[0] = *connections
            .get(&current[0])
            .expect("Connection for 0 not found")
            .iter()
            .filter(|&c| !by_id.contains_key(c) && (edges.contains(c) || corners.contains(c)))
            .next()
            .expect("Visited all connections for 0?!");
        current[1] = *connections
            .get(&current[1])
            .expect("Connection for 1 not found")
            .iter()
            .filter(|&c| !by_id.contains_key(c) && (edges.contains(c) || corners.contains(c)))
            .next()
            .expect("Visited all connections for 1?!");

        if corners.contains(&current[0]) {
            break;
        }
    }

    by_id.insert(
        current[0],
        Point {
            x: next_coordinate,
            y: 0,
        },
    );
    by_id.insert(
        current[1],
        Point {
            x: 0,
            y: next_coordinate,
        },
    );

    for (id, coordinates) in &by_id {
        by_coordinate.insert(*coordinates, *id);
    }

    // Then starting from the upper left corner, fill in the rest of the rows by looking to the left and up
    // and determining the intersection
    for y in 1..=next_coordinate {
        for x in 1..=next_coordinate {
            let coordinate = Point { x, y };
            let left_id = by_coordinate
                .get(&coordinate.left())
                .expect("Left not found?");
            let up_id = by_coordinate.get(&coordinate.up()).expect("Up not found?");
            let id = *connections
                .get(left_id)
                .expect("Left connection not found")
                .intersection(connections.get(up_id).expect("Up connection not found"))
                .filter(|c| !by_id.contains_key(*c))
                .next()
                .expect("Intersection not found");
            by_id.insert(id, coordinate);
            by_coordinate.insert(coordinate, id);
        }
    }

    // Then print out the coordinates of 1, 2, 3, and 2026... Since we pick a corner at random and X, Y
    // directions at random, I ran it a few times until I happened to stumble on the correct orientation
    // Then I just had to transpose the 2026 coordinates to get the answer...
    println!("1: {:?}", by_id.get(&1));
    println!("2: {:?}", by_id.get(&2));
    println!("3: {:?}", by_id.get(&3));
    println!("2026: {:?}", by_id.get(&2026));
}
