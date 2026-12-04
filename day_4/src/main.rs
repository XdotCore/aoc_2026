use std::{collections::{HashSet, VecDeque}, fs, path::Path};

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    enum Color {
        Unknown,
        Red,
        Orange,
        Yellow,
        Green,
        Blue,
        Violet,
    }

    let input = input.lines()
        .map(|line| {
            line.chars()
                .filter_map(|c| {
                    match c {
                        '?' => Some(Color::Unknown),
                        'r' => Some(Color::Red),
                        'o' => Some(Color::Orange),
                        'y' => Some(Color::Yellow),
                        'g' => Some(Color::Green),
                        'b' => Some(Color::Blue),
                        'v' => Some(Color::Violet),
                        _ => None,
                    }
                })
                .collect::<VecDeque<_>>()
        })
        .filter(|line| line.len() > 0);

    fn resolve_barcode(input: impl Iterator<Item = VecDeque<Color>>) -> usize {
        input.fold(0, |total, mut line| {
            let unique = line.iter()
                .copied()
                .filter_map(|color| match color {
                    Color::Unknown => None,
                    _ => Some(color),
                })
                .collect::<HashSet<_>>()
                .len();
            if unique == 0 {
                return total + 1;
            }

            let mut working = line.drain(0..unique - 1)
                .collect::<Vec<_>>();

            while let Some(c) = line.pop_front() {
                working.push(c);
                if line.is_empty() {
                    break;
                }

                let mut all_repeat = true;
                for (i, c) in working.iter().copied().enumerate() {
                    let a = line.iter()
                        .copied()
                        .skip(i)
                        .step_by(working.len());

                    let repetition = a
                        .fold(Some(c), |repeated_color, c| {
                            match c {
                                Color::Unknown => repeated_color,
                                _ => match repeated_color {
                                    Some(r) => match r {
                                        Color::Unknown => Some(c),
                                        _ if c == r => repeated_color,
                                        _ => None,
                                    }
                                    None => None,
                                }
                            }
                        });

                    if repetition.is_none() {
                        all_repeat = false;
                        break;
                    }
                }

                if all_repeat {
                    break;
                }
            }

            total + working.len()
        })
    }

    let a = resolve_barcode(input.clone());

    let big = input.reduce(|mut big, mut little| {
        big.append(&mut little);
        big
    }).unwrap();
    let b = resolve_barcode([big].into_iter());

    println!("a: {a}, b: {b}");
}
