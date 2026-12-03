use std::{collections::HashMap, fs, path::Path};

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let op = match std::env::args().nth(2).unwrap_or_default().as_str() {
        "<" => false,
        _ => true,
    };

    let mut input = input.lines()
        .filter_map(|line| {
            line.parse::<u32>()
                .ok()
        })
        .fold(HashMap::<u32, u32>::new(), |mut map, val | {
            map.entry(val).and_modify(|c| *c += 1).or_insert(1);
            map
        })
        .into_iter()
        .collect::<Vec<_>>();
    input.sort_by(|a, b| {
        if op {
            b.1.cmp(&a.1)
        }
        else {
            a.1.cmp(&b.1)
        }
    });
    let result = input.iter()
        .take(3)
        .fold(1, |m, (val, _)| {
            m * val
        });
    println!("{result}");
}
