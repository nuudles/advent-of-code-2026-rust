use std::{collections::HashSet, str::FromStr};

use crate::{parse_nums::parse_nums, selfprint::SelfPrint};

#[derive(Debug, Eq, PartialEq, Hash)]
enum Button {
    Digit { a: u64 },
    Multiply { a: u64 },
    Divide { a: u64 },
    Replace { a: u64, b: u64 },
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut nums = parse_nums::<u64>(s);
        if s == "[oct]" {
            Ok(Button::Oct)
        } else if s == "[bksp]" {
            Ok(Button::Bksp)
        } else if s.starts_with("[*") {
            Ok(Button::Multiply {
                a: nums.next().expect("Multiple A not found"),
            })
        } else if s.starts_with("[/") {
            Ok(Button::Divide {
                a: nums.next().expect("Divide A not found"),
            })
        } else if s.contains("->") {
            Ok(Button::Replace {
                a: nums.next().expect("Replace A not found"),
                b: nums.next().expect("Replace B not found"),
            })
        } else {
            Ok(Button::Digit {
                a: nums.next().expect("Digit A not found"),
            })
        }
    }
}

fn next_numbers(start: u64, buttons: &HashSet<Button>) -> HashSet<u64> {
    let mut next = HashSet::new();

    for button in buttons {
        match button {
            Button::Digit { a } => {
                next.insert(start * 10 + *a);
            }
            Button::Multiply { a } => {
                next.insert(start * *a);
            }
            Button::Divide { a } => {
                next.insert(start / *a);
            }
            Button::Replace { a, b } => {
                if *a == 0 && start == 0 {
                    next.insert(*b);
                }

                let mut from = start;
                let mut new = 0;
                let mut multiplier = 1;
                while from > 0 {
                    let digit = from % 10;
                    if digit == *a {
                        new = *b * multiplier + new;
                    } else {
                        new = digit * multiplier + new;
                    }
                    from /= 10;
                    multiplier *= 10;
                }
                next.insert(new);
            }
            Button::Oct => {
                let oct = format!("{:o}", start);
                next.insert(oct.parse().expect("Could not parse oct?"));
            }
            Button::Bksp => {
                next.insert(start / 10);
            }
        }
    }

    next
}

pub fn part1(input: String) {
    let buttons = input
        .split_whitespace()
        .flat_map(Button::from_str)
        .collect::<HashSet<_>>();

    let mut step = HashSet::<u64>::new();
    step.insert(0);

    for _ in 0..3 {
        let mut next = HashSet::new();
        for x in &step {
            for y in next_numbers(*x, &buttons) {
                next.insert(y);
            }
        }
        step = next;
    }
    step.iter().sum::<u64>().print();
}

pub fn part2(input: String) {
    let buttons = input
        .split_whitespace()
        .flat_map(Button::from_str)
        .collect::<HashSet<_>>();

    let mut step = HashSet::<u64>::new();
    step.insert(0);

    loop {
        let mut next = HashSet::new();
        for x in &step {
            for y in next_numbers(*x, &buttons) {
                if y < 10000 {
                    next.insert(y);
                }
            }
        }
        if step == next {
            break;
        }
        step = next;
    }
    step.iter().sum::<u64>().print();
}
