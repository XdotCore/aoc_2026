use std::{fs, path::Path};

//use itertools::{FoldWhile::{Continue, Done}, Itertools};

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let (seed, start, end) = {
        let mut inputs = input.lines()
            .zip([
                "Seed: ".len(),
                "Password start: ".len(),
                "Password length: ".len(),
            ])
            .map(|(line, skip)| &line[skip..]);

        let seed = inputs.next()
            .map(|a| a.as_bytes()) // for performance
            .unwrap(); // for performance
        let start = inputs.next()
            .and_then(|a| a.parse::<usize>().ok())
            .unwrap();
        let start = start - 1; // 1 based index
        let length = inputs.next()
            .and_then(|a| a.parse::<usize>().ok())
            .unwrap();

        (seed, start, start + length)
    };

    // part 1 iterator solution
    /*let string = (0..usize::MAX)
        .fold_while(seed.to_owned(), |mut string, step| {
            if string.len() >= end {
                Done(string)
            }
            else {
                string.append(
                    &mut string[step..=step + step].iter()
                        .copied()
                        .rev()
                        .collect()
                );
                Continue(string)
            }
        }).into_inner();
    let password = str::from_utf8(&string[start..end]).unwrap();

    println!("password: {password}");*/

    // part 2
    fn prev_step_index(i: usize, seed_len: usize) -> usize {
        // find the greatest triangular number less than i starting after the seed
        let i = i - seed_len;
        let n = ((1 + (8 * i)).isqrt() - 1) / 2; // reduced form of n(n+1)/2 <= i
        let t = (n * (n + 1)) / 2; // the triangular number

        // apply reverse rule
        n + (n - (i - t))
    }

    fn get_index_value(mut i: usize, seed: &[u8]) -> u8 {
        loop {
            if let Some(&letter) = seed.get(i) {
                return letter;
            }

            i = prev_step_index(i, seed.len());
        }
    }

    fn get_password(start: usize, end: usize, seed: &[u8]) -> String {
        (start..end)
            .map(|i| get_index_value(i, seed) as char)
            .collect()
    }
    
    const PART_2_INCREMENT: usize = 100000000000000;
    let p1 = get_password(start, end, seed);
    let p2 = get_password(start + PART_2_INCREMENT, end + PART_2_INCREMENT, seed);
    println!("1: {p1}, 2: {p2}");
}
