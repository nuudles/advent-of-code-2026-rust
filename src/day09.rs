use std::collections::{HashMap, HashSet};

use itertools::iproduct;
use pathfinding::num_traits::ToPrimitive;

use crate::point::Point;

fn candidates(
    tiles: &HashMap<Point<i64>, char>,
    point: &Point<i64>,
    max_x: i64,
    max_y: i64,
) -> HashSet<char> {
    let mut possible = HashSet::from(['F', '7', 'L', 'J', '-', '|']);
    if point.x == 0
        || matches!(
            tiles.get(&point.left()),
            Some('#') | Some('7') | Some('J') | Some('|')
        )
    {
        possible.remove(&'7');
        possible.remove(&'J');
        possible.remove(&'-');
    } else if matches!(tiles.get(&point.left()), Some('F') | Some('L') | Some('-')) {
        possible.remove(&'F');
        possible.remove(&'L');
        possible.remove(&'|');
    }
    if point.y == 0
        || matches!(
            tiles.get(&point.up()),
            Some('#') | Some('L') | Some('J') | Some('-')
        )
    {
        possible.remove(&'L');
        possible.remove(&'J');
        possible.remove(&'|');
    } else if matches!(tiles.get(&point.up()), Some('F') | Some('7') | Some('|')) {
        possible.remove(&'F');
        possible.remove(&'7');
        possible.remove(&'-');
    }
    if point.x == max_x - 1
        || matches!(
            tiles.get(&point.right()),
            Some('#') | Some('F') | Some('L') | Some('|')
        )
    {
        possible.remove(&'F');
        possible.remove(&'L');
        possible.remove(&'-');
    } else if matches!(tiles.get(&point.right()), Some('J') | Some('7') | Some('-')) {
        possible.remove(&'J');
        possible.remove(&'7');
        possible.remove(&'|');
    }
    if point.y == max_y - 1
        || matches!(
            tiles.get(&point.down()),
            Some('#') | Some('F') | Some('7') | Some('-')
        )
    {
        possible.remove(&'F');
        possible.remove(&'7');
        possible.remove(&'|');
    } else if matches!(tiles.get(&point.down()), Some('J') | Some('L') | Some('|')) {
        possible.remove(&'J');
        possible.remove(&'L');
        possible.remove(&'-');
    }
    possible
}

fn resolve_definite_tiles(tiles: &mut HashMap<Point<i64>, char>, max_x: i64, max_y: i64) {
    let mut size = tiles.len();
    loop {
        for y in 0..max_y {
            for x in 0..max_x {
                let p = Point { x, y };
                if tiles.contains_key(&p) {
                    continue;
                }

                let possible = candidates(tiles, &p, max_x, max_y);

                if possible.len() == 1
                    && let Some(c) = possible.iter().next()
                {
                    tiles.insert(p, *c);
                } else {
                    // println!("{:?} {:?}", p, possible);
                }
            }
        }

        if size == tiles.len() {
            break;
        }
        size = tiles.len();
    }
}

fn print_tiles(tiles: &HashMap<Point<i64>, char>, max_x: i64, max_y: i64) {
    for y in 0..max_y {
        for x in 0..max_x {
            if let Some(c) = tiles.get(&Point { x, y }) {
                print!("{}", c);
            } else {
                print!(".");
            }
        }
        println!();
    }
}

fn time_to_print(tiles: &HashMap<Point<i64>, char>) -> i64 {
    tiles
        .iter()
        .map(|(p, c)| {
            (1 + p.y + 1000 * p.x)
                * match *c {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                }
        })
        .sum()
}

pub fn part1(input: String) {
    let mut tiles = HashMap::<Point<i64>, char>::new();
    let max_x = input
        .lines()
        .next()
        .expect("No line found?!")
        .chars()
        .count() as i64;
    let max_y = input.lines().count() as i64;
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != '.' {
                tiles.insert(
                    Point {
                        x: x.to_i64().expect("X to i64 error"),
                        y: y.to_i64().expect("Y to i64 error"),
                    },
                    c,
                );
            }
        }
    }

    resolve_definite_tiles(&mut tiles, max_x, max_y);

    println!("{}", time_to_print(&tiles));
}

fn connections(point: &Point<i64>, tiles: &HashMap<Point<i64>, char>) -> (Point<i64>, Point<i64>) {
    let tile = tiles.get(point).expect("Tile not found for connections?!");
    match tile {
        'F' => (point.right(), point.down()),
        '7' => (point.left(), point.down()),
        'L' => (point.right(), point.up()),
        'J' => (point.left(), point.up()),
        '-' => (point.left(), point.right()),
        '|' => (point.up(), point.down()),
        _ => panic!("Invalid tile for connections"),
    }
}

fn has_small_loop(
    from: &Point<i64>,
    tiles: &HashMap<Point<i64>, char>,
    max_x: i64,
    max_y: i64,
) -> bool {
    let mut seen = HashSet::new();
    seen.insert(from.clone());

    let (mut a, mut b) = (from.clone(), from.clone());

    if !tiles.contains_key(&a) || !tiles.contains_key(&b) {
        return false;
    }

    loop {
        let (a_1, a_2) = connections(&a, tiles);
        let (b_1, b_2) = connections(&b, tiles);

        if seen.contains(&a_1) && seen.contains(&a_2) && seen.contains(&b_1) && seen.contains(&b_2)
        {
            break;
        }

        if !tiles.contains_key(&a_1)
            || !tiles.contains_key(&a_2)
            || !tiles.contains_key(&b_1)
            || !tiles.contains_key(&b_2)
        {
            return false;
        }

        if seen.contains(&a_1) {
            a = a_2;
        } else {
            a = a_1;
        }
        seen.insert(a.clone());
        if seen.contains(&b_1) {
            b = b_2;
        } else {
            b = b_1;
        }
        seen.insert(b.clone());
    }

    seen.len() < tiles.iter().filter(|(_, c)| **c != '#').count()
}

pub fn part2(input: String) {
    let mut tiles = HashMap::<Point<i64>, char>::new();
    let max_x = input
        .lines()
        .next()
        .expect("No line found?!")
        .chars()
        .count() as i64;
    let max_y = input.lines().count() as i64;
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c != '.' {
                tiles.insert(
                    Point {
                        x: x.to_i64().expect("X to i64 error"),
                        y: y.to_i64().expect("Y to i64 error"),
                    },
                    c,
                );
            }
        }
    }

    resolve_definite_tiles(&mut tiles, max_x, max_y);

    while tiles.len().to_i64().unwrap_or_default() < max_x * max_y {
        let mut possibilities = HashMap::<Point<i64>, HashSet<char>>::new();

        let remaining = iproduct!(0..max_x, 0..max_y)
            .map(|(x, y)| Point { x, y })
            .filter(|p| !tiles.contains_key(&p));

        for point in remaining {
            let possible = candidates(&tiles, &point, max_x, max_y);

            for c in possible {
                let mut new_tiles = tiles.clone();
                new_tiles.insert(point, c);
                resolve_definite_tiles(&mut new_tiles, max_x, max_y);

                if !has_small_loop(&point, &new_tiles, max_x, max_y) {
                    possibilities.entry(point).or_default().insert(c);
                }
            }
        }

        for (p, s) in possibilities.iter().filter(|(_, s)| s.len() == 1) {
            tiles.insert(*p, *s.iter().next().expect("Supposed to filter len == 1"));
            resolve_definite_tiles(&mut tiles, max_x, max_y);
        }
    }

    println!("{}", time_to_print(&tiles));
}
