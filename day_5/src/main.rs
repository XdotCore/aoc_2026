use std::{collections::HashMap, fs, path::Path, str::FromStr};

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let mut input = fs::read_to_string(input).unwrap();
    input.retain(|c| !c.is_whitespace());

    // really bad parsing code :D
    let mut buttons = Vec::new();
    while let Some(open) = input.find('[') && let Some(close) = input.find(']') {
        let op = input.drain(open..=close)
            .skip(1)
            .take(close - open - 1)
            .collect::<String>()
            .parse::<Op>()
            .unwrap();

        buttons.push(op);
    }
    
    // just brute force this shit
    let a = brute_force(&buttons, 3, usize::MAX);
    let b = brute_force(&buttons, usize::MAX, 9999);
    println!("a: {a}, b: {b}");
}

fn brute_force(buttons: &Vec<Op>, max_depth: usize, max_val: usize) -> usize {
    let mut possible = HashMap::from([(0usize, 0usize)]);

    loop {
        // need to find and insert new values in 2 steps due to borrowing rules
        let mut new_vals = HashMap::new();

        for (&val, &depth) in &possible {
            let new_depth = depth + 1;
            if new_depth > max_depth {
                continue;
            }

            for button in buttons {
                let new_val = button.apply(val);
                if new_val > max_val {
                    continue;
                }
                
                // values found at a shallower depth than before can have more ops squeezed out of them
                match possible.get(&new_val) {
                    None => {
                        new_vals.insert(new_val, new_depth);
                    }
                    Some(depth) if *depth > new_depth => {
                        new_vals.insert(new_val, new_depth);
                    }
                    Some(_) => continue,
                }
            }
        }
        
        if new_vals.len() < 1 {
            break;
        }
        else {
            for (val, depth) in new_vals {
                possible.insert(val, depth);
            }
        }
    }

    possible.iter().map(|(&val, _)| val)
        .sum()
}

#[derive(Debug, Clone, Copy)]
enum Op {
    Append{ val: usize, digits: u32 },
    Multiply(usize),
    Divide(usize),
    Replace(char, char),
    Octal,
    Backspace,
}

impl Op {
    fn apply(self, val: usize) -> usize {
        match self {
            Self::Append { val: val_2, digits } => val * 10usize.pow(digits) + val_2,
            Self::Multiply(val_2) => val * val_2,
            Self::Divide(val_2) => val / val_2,
            Self::Replace(a, b) => {
                val.to_string()
                    .replace(a, &b.to_string())
                    .parse()
                    .unwrap()
            }
            Self::Octal => {
                format!("{val:o}")
                    .parse()
                    .unwrap()
            }
            Self::Backspace => val / 10,
        }
    }
}

// really bad parsing code :D
impl FromStr for Op {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            _ if s.starts_with('*') => Self::Multiply(
                s[1..]
                    .parse()
                    .unwrap()
            ),
            _ if s.starts_with('/') => Self::Divide(
                s[1..]
                    .parse()
                    .unwrap()
            ),
            _ if s.contains("->") => {
                let mut split = s.split("->");
                let a = split.next().unwrap().chars().nth(0).unwrap();
                let b = split.next().unwrap().chars().nth(0).unwrap();
                Self::Replace(a, b)
            }
            _ => Self::Append {
                val: s.parse().unwrap(),
                digits: s.len() as _,
            }
        })
    }
}
