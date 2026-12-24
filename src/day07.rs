// day07.rs.bak Dec 21

use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use itertools::Itertools;
use lazy_static::lazy_static;
use nalgebra::DMatrix;
use pathfinding::num_traits::ToPrimitive;
use regex::Regex;

use crate::point::Point;

#[derive(Debug, Eq, PartialEq, Hash, Clone)]
enum Instruction {
    At(String, Point<i64>),
    Offset(String, Point<i64>, String),
    Between(String, String, String),
}

impl Instruction {
    fn source(&self) -> &str {
        match self {
            Instruction::At(source, _) => source,
            Instruction::Offset(source, _, _) => source,
            Instruction::Between(source, _, _) => source,
        }
    }

    fn references(&self) -> HashSet<&String> {
        match self {
            Instruction::At(_, _) => HashSet::new(),
            Instruction::Offset(_, _, a) => HashSet::from([a]),
            Instruction::Between(_, a, b) => HashSet::from([a, b]),
        }
    }
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        lazy_static! {
            static ref RE: Regex = Regex::new(
                r"(\w+) is (?:at (\d+),(\d+)|\+?(-?\d+),\+?(-?\d+) from (\w+)|between (\w+) and (\w+))"
            ).expect("Invalid Regex");
        }

        let captures = RE.captures(s).ok_or("Could not parse string")?;
        let source = captures
            .get(1)
            .expect("Source not found")
            .as_str()
            .to_string();

        if let Some(x) = captures.get(2)
            && let Some(y) = captures.get(3)
        {
            Ok(Instruction::At(
                source,
                Point {
                    x: x.as_str().parse().expect("x could not be parsed"),
                    y: y.as_str().parse().expect("y could not be parsed"),
                },
            ))
        } else if let Some(dx) = captures.get(4)
            && let Some(dy) = captures.get(5)
            && let Some(from) = captures.get(6)
        {
            Ok(Instruction::Offset(
                source,
                Point {
                    x: dx.as_str().parse().expect("dx could not be parsed"),
                    y: dy.as_str().parse().expect("dy could not be parsed"),
                },
                from.as_str().to_string(),
            ))
        } else if let Some(first) = captures.get(7)
            && let Some(second) = captures.get(8)
        {
            Ok(Instruction::Between(
                source,
                first.as_str().to_string(),
                second.as_str().to_string(),
            ))
        } else {
            Err("Could not parse".to_string())
        }
    }
}

fn coordinate_for_source(
    source: &str,
    instructions: &HashMap<String, Vec<Instruction>>,
    visited: &mut HashSet<String>,
    cache: &mut HashMap<String, Point<i64>>,
) -> Option<Point<i64>> {
    if let Some(p) = cache.get(source) {
        return Some(*p);
    }

    if visited.contains(source) {
        return None;
    }

    visited.insert(source.to_string());

    if let Some(list) = instructions.get(source) {
        for instruction in list {
            // println!("{:?}", instruction);

            let mut new_visited = visited.clone();

            match instruction {
                Instruction::At(_, point) => {
                    cache.insert(source.to_string(), *point);
                    return Some(*point);
                }
                Instruction::Offset(_, offset, from) => {
                    if let Some(other) =
                        coordinate_for_source(from, instructions, &mut new_visited, cache)
                    {
                        let point = other + *offset;
                        cache.insert(source.to_string(), point);
                        return Some(point);
                    } else {
                        continue;
                    }
                }
                Instruction::Between(_, first, second) => {
                    if let Some(a) =
                        coordinate_for_source(first, instructions, &mut new_visited, cache)
                        && let Some(b) =
                            coordinate_for_source(second, instructions, &mut new_visited, cache)
                    {
                        let point = Point {
                            x: a.x.midpoint(b.x),
                            y: a.y.midpoint(b.y),
                        };
                        cache.insert(source.to_string(), point);
                        return Some(point);
                    } else {
                        continue;
                    }
                }
            }
        }
    }
    println!("Could not find {}", source);
    None
}

pub fn part1(input: String) {
    let mut instructions = HashMap::<String, Vec<Instruction>>::new();
    for instruction in input.lines().flat_map(Instruction::from_str) {
        instructions
            .entry(instruction.source().to_string())
            .or_default()
            .push(instruction.clone());
    }

    let mut next = HashMap::<String, Vec<Instruction>>::new();
    for (_, vec) in instructions.iter() {
        for combination in vec
            .iter()
            .filter(|i| matches!(i, Instruction::Offset(_, _, _)))
            .combinations(2)
        {
            match (combination[0], combination[1]) {
                (
                    Instruction::Offset(_, offset_a, from_a),
                    Instruction::Offset(_, offset_b, from_b),
                ) => {
                    next.entry(from_a.clone())
                        .or_default()
                        .push(Instruction::Offset(
                            from_a.clone(),
                            Point {
                                x: offset_b.x - offset_a.x,
                                y: offset_b.y - offset_a.y,
                            },
                            from_b.clone(),
                        ));
                    next.entry(from_b.clone())
                        .or_default()
                        .push(Instruction::Offset(
                            from_b.clone(),
                            Point {
                                x: offset_a.x - offset_b.x,
                                y: offset_a.y - offset_b.y,
                            },
                            from_a.clone(),
                        ));
                }
                _ => {
                    panic!("We should have two offsets here")
                }
            }
        }
        for combination in vec
            .iter()
            .filter(|i| matches!(i, Instruction::Between(_, _, _)))
            .combinations(2)
        {
            match (combination[0], combination[1]) {
                (
                    Instruction::Between(_, first_a, second_a),
                    Instruction::Between(_, first_b, second_b),
                ) => {
                    if let Some((left, right)) = if first_a == first_b {
                        Some((second_a, second_b))
                    } else if first_a == second_b {
                        Some((second_a, first_b))
                    } else if second_a == first_b {
                        Some((first_a, second_b))
                    } else if second_a == second_b {
                        Some((first_a, first_b))
                    } else {
                        None
                    } {
                        next.entry(left.clone())
                            .or_default()
                            .push(Instruction::Offset(
                                left.clone(),
                                Point { x: 0, y: 0 },
                                right.clone(),
                            ));
                        next.entry(right.clone())
                            .or_default()
                            .push(Instruction::Offset(
                                right.clone(),
                                Point { x: 0, y: 0 },
                                left.clone(),
                            ));
                    }
                }
                _ => {
                    panic!("We should have two Betweens here!")
                }
            }
        }
    }

    for (source, vec) in next {
        instructions.entry(source).or_default().extend(vec);
    }

    let mut cache = HashMap::new();

    let shovel = coordinate_for_source("SHOVEL", &instructions, &mut HashSet::new(), &mut cache)
        .expect("SHOVEL not found");
    println!("{},{}", shovel.x, shovel.y);
}

fn rref_f64(mut mat: DMatrix<f64>, tol: f64) -> DMatrix<f64> {
    let (rows, cols) = mat.shape();
    let mut lead = 0;

    for r in 0..rows {
        if cols <= lead {
            break;
        }
        let mut i = r;
        while mat[(i, lead)].abs() <= tol {
            i += 1;
            if rows == i {
                i = r;
                lead += 1;
                if cols == lead {
                    return mat;
                }
            }
        }

        mat.swap_rows(i, r);

        let val = mat[(r, lead)];
        if val.abs() > tol {
            for j in 0..cols {
                mat[(r, j)] /= val;
            }
        }

        for i in 0..rows {
            if i != r {
                let factor = mat[(i, lead)];
                for j in 0..cols {
                    mat[(i, j)] -= factor * mat[(r, j)];
                }
            }
        }
        lead += 1;
    }
    mat
}

pub fn part2(input: String) {
    let mut indices = HashMap::new();
    let mut coefficient_rows = vec![];

    fn get_index(node: &str, indices: &mut HashMap<String, usize>) -> usize {
        if let Some(index) = indices.get(node) {
            return *index;
        }
        let index = indices.len();
        indices.insert(node.to_string(), index);
        index
    }

    indices.insert("X".to_string(), 0);

    for instruction in input.lines().flat_map(Instruction::from_str) {
        match instruction {
            Instruction::At(source, point) => {
                let index = get_index(&source, &mut indices);

                let mut row = HashMap::new();
                row.insert(index * 2, 1);
                row.insert(index * 2 + 1, 1);
                row.insert(usize::MAX - 1, point.x);
                row.insert(usize::MAX, point.y);
                coefficient_rows.push(row);
            }
            Instruction::Offset(source, offset, from) => {
                let index = get_index(&source, &mut indices);
                let from_index = get_index(&from, &mut indices);

                let mut row = HashMap::new();
                row.insert(index * 2, 1);
                row.insert(index * 2 + 1, 1);
                row.insert(from_index * 2, -1);
                row.insert(from_index * 2 + 1, -1);
                row.insert(usize::MAX - 1, offset.x);
                row.insert(usize::MAX, offset.y);
                coefficient_rows.push(row);
            }
            Instruction::Between(source, first, second) => {
                let index = get_index(&source, &mut indices);
                let first_index = get_index(&first, &mut indices);
                let second_index = get_index(&second, &mut indices);

                let mut row = HashMap::new();
                row.insert(index * 2, 2);
                row.insert(index * 2 + 1, 2);
                row.insert(first_index * 2, -1);
                row.insert(first_index * 2 + 1, -1);
                row.insert(second_index * 2, -1);
                row.insert(second_index * 2 + 1, -1);
                row.insert(usize::MAX - 1, 0);
                row.insert(usize::MAX, 0);
                coefficient_rows.push(row);
            }
        }
    }

    let mut matrix_data = vec![];
    for row in &coefficient_rows {
        for i in 0..indices.len() * 2 {
            if let Some(coefficient) = row.get(&i) {
                matrix_data.push(
                    coefficient
                        .to_f64()
                        .expect("Could not convert coefficient to f64"),
                );
            } else {
                matrix_data.push(0f64);
            }
        }
        let x_value = row.get(&(usize::MAX - 1)).expect("X value not found");
        let y_value = row.get(&(usize::MAX)).expect("Y value not found");
        matrix_data.push(x_value.to_f64().expect("Could not convert x to f64"));
        matrix_data.push(y_value.to_f64().expect("Could not convert y to f64"));
    }

    let mut matrix =
        DMatrix::from_vec(indices.len() * 2 + 2, coefficient_rows.len(), matrix_data).transpose();

    matrix = rref_f64(matrix, 0.01);

    println!(
        "{},{}",
        matrix[(0, indices.len() * 2)],
        matrix[(0, indices.len() * 2 + 1)]
    );
}
