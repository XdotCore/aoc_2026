use std::{fs, path::Path};

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let part = match std::env::args().nth(2).unwrap_or_default().parse().unwrap_or_default() {
        2 => 2,
        _ => 1,
    };

    let instructions = input.chars()
        .filter_map(|c| {
            match c {
                'r' => Some(0),
                'o' => Some(1),
                'y' => Some(2),
                'g' => Some(3),
                'b' => Some(4),
                'v' => Some(5),
                _ => None,
            }
        });

    let result = if part == 1 {
        let (_, count) = instructions.fold((0, 0), |(curr, count), next| {
            let mut diff = next - curr % 6;
            if diff <= 0 {
                diff += 6;
            }

            (next, count + diff)
        });

        count
    }
    else {
        let mut instructions = instructions.collect::<Vec<_>>();

        let mut curr = 0;
        let mut count = 0;
        while !instructions.is_empty() {
            let (next, dist, i) = (1..=6).rev()
                .find_map(|dist| {
                    let next = (curr + dist) % 6;

                    instructions.iter().position(|&val| val == next)
                        .map(|i| (next, dist, i))
                })
                .unwrap();

            curr = next;
            count += dist;
            instructions.remove(i);
        }

        count
    };

    println!("{result}");
}
