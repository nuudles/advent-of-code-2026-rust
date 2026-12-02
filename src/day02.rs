use itertools::Itertools;

pub fn part1(input: String) {
    let mut waypoints = "roygbv".chars().cycle();
    _ = waypoints.next();
    let mut distance = 0;
    for c in input.chars() {
        loop {
            distance += 1;
            let w = waypoints.next().expect("Should be a cycle...");
            if w == c {
                break;
            }
        }
    }
    println!("{}", distance);
}

pub fn part2(input: String) {
    let rearranged = input
        .chars()
        .sorted_by_key(|c| "rvbgyo".find(*c).expect("Not found?"));

    let mut waypoints = "roygbv".chars().cycle();
    _ = waypoints.next();
    let mut distance = 0;
    for c in rearranged {
        loop {
            distance += 1;
            let w = waypoints.next().expect("Should be a cycle...");
            if w == c {
                break;
            }
        }
    }
    println!("{}", distance);
}
