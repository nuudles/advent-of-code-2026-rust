use crate::parse_nums::parse_nums;

pub fn part1(input: String) {
    let mut lines = input.lines();
    let mut seed = lines
        .next()
        .expect("Seed not found")
        .split_once(": ")
        .expect("Split not found")
        .1
        .to_string();
    let start = parse_nums::<usize>(lines.next().expect("Start not found"))
        .next()
        .expect("Could not parse start");
    let length = parse_nums::<usize>(lines.next().expect("Length not found"))
        .next()
        .expect("Could not parse length");

    let mut step = 0;
    while seed.len() < start + length {
        let substr = seed[step..step + step + 1]
            .to_string()
            .chars()
            .rev()
            .collect::<String>();

        seed += &substr;
        step += 1;
    }
    println!("{}", &seed[start - 1..start + length - 1]);
}

pub fn part2(input: String) {
    let mut lines = input.lines();
    let seed = lines
        .next()
        .expect("Seed not found")
        .split_once(": ")
        .expect("Split not found")
        .1
        .to_string();
    let start = parse_nums::<usize>(lines.next().expect("Start not found"))
        .next()
        .expect("Could not parse start")
        + 100000000000000;
    let length = parse_nums::<usize>(lines.next().expect("Length not found"))
        .next()
        .expect("Could not parse length");

    let mut windows = vec![];
    let mut index = seed.len();
    windows.push(index);
    let mut window_length = 1;
    while index < start + length {
        index += window_length;
        window_length += 1;
        windows.push(index);
    }

    let mut password = String::new();
    for i in start - 1..start - 1 + length {
        let mut seeking = i;

        let mut current = windows
            .iter()
            .enumerate()
            .rev()
            .find(|(_, a)| **a <= seeking)
            .expect("Not found");

        loop {
            let offset = seeking - current.1;
            let distance_to_end_of_window = current.0 - offset;
            seeking = distance_to_end_of_window + current.0;

            if seeking < seed.len() {
                break;
            }

            current = windows
                .iter()
                .enumerate()
                .rev()
                .find(|(_, a)| **a <= seeking)
                .unwrap_or((usize::MAX, &usize::MAX));
        }

        password.push(seed.chars().nth(seeking).expect("Seed character not found"));
    }
    println!("{}", password);
}
