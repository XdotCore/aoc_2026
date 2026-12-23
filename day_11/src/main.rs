use std::{collections::VecDeque, fs, ops::Range, path::Path};

use chumsky::prelude::*;
use enum_display::EnumDisplay;
use itertools::Itertools;

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let (lexed, errors) = Lexed::parser_vec().parse(&input).into_output_errors();

    for error in errors {
        println!("lexing error: {error}");
    }

    let Some(lexed) = lexed else {
        println!("no lexed.");
        return;
    };

    let (ops, errors) = Op::parser_vec().parse(&lexed).into_output_errors();

    for error in errors {
        println!("op error: {error}");
    }

    let Some(ops) = ops else {
        println!("no ops.");
        return;
    };

    let part_1 = Op::run(&ops, 2026);
    let part_2 = Op::run_rev(&ops, 2026).len();
    println!("1: {part_1}, 2: {part_2}");
}

type Err<'src, T> = chumsky::extra::Err<Rich<'src, T>>;

#[derive(Debug, Clone, PartialEq, EnumDisplay)]
enum Lexed {
    #[display("{0}")]
    Int(isize),
    #[display("acc")]
    Acc,
    #[display("=")]
    Eq,
    #[display("+")]
    Add,
    #[display("-")]
    Sub,
    #[display("if")]
    If,
    #[display(">")]
    GT,
    #[display("<")]
    LT,
}

impl Lexed {
    fn parser<'src>() -> impl Parser<'src, &'src str, Self, Err<'src, char>> {
        let int = text::digits(10)
            .to_slice()
            .try_map(|s: &'src str, span| s
                .parse::<isize>()
                .map_err(|e| Rich::custom(span, e.to_string())));
        let plus_int = just('+').ignore_then(int.clone());
        let minus_int = just('-').ignore_then(int.clone()).map(|int| -int);
        let int = choice((int, plus_int, minus_int)).map(Self::Int);

        let acc = just("acc").to(Self::Acc);
        let eq = just('=').to(Self::Eq);
        let add = just('+').to(Self::Add);
        let sub = just('-').to(Self::Sub);
        let r#if = just("if").to(Self::If);
        let gt = just('>').to(Self::GT);
        let lt = just('<').to(Self::LT);

        choice((int, acc, eq, add, sub, r#if, gt, lt))
    }

    fn parser_vec<'src>() -> impl Parser<'src, &'src str, Vec<Self>, Err<'src, char>> {
        Self::parser()
            .padded()
            .repeated()
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Val {
    Int(isize),
    Acc,
}

impl Val {
    fn parser<'src>() -> impl Parser<'src, &'src [Lexed], Self, Err<'src, Lexed>> + Clone {
        let int = select!(Lexed::Int(i) => i).map(Val::Int);
        let acc = just(Lexed::Acc).to(Val::Acc);
        choice((int, acc))
    }

    fn get(self, acc: isize) -> isize {
        match self {
            Self::Int(int) => int,
            Self::Acc => acc,
        }
    }
}

macro_rules! binary {
    ($lex:expr, $map:expr, $val:expr) => {{
        binary!($lex, $map, $val, $val)
    }};
    ($lex:expr, $map:expr, $val_a:expr, $val_b:expr) => {{
        $val_a.clone()
            .then_ignore(just($lex))
            .then($val_b.clone())
            .map(|(a, b)| $map(a, b))
    }};
}

#[derive(Debug, Clone)]
enum Cmp {
    GT(Val, Val),
    LT(Val, Val),
}

impl Cmp {
    fn parser<'src>() -> impl Parser<'src, &'src [Lexed], Self, Err<'src, Lexed>> + Clone {
        let gt = binary!(Lexed::GT, Cmp::GT, Val::parser());
        let lt = binary!(Lexed::LT, Cmp::LT, Val::parser());
        choice((gt, lt))
    }

    fn compare(&self, acc: isize) -> bool {
        match self {
            Self::GT(a, b) => a.get(acc) > b.get(acc),
            Self::LT(a, b) => a.get(acc) < b.get(acc),
        }
    }
}

#[derive(Debug, Clone)]
enum Op {
    Add(Val, Val),
    Sub(Val, Val),
    If(Box<Self>, Cmp),
}

impl Op {
    fn parser<'src>() -> impl Parser<'src, &'src [Lexed], Self, Err<'src, Lexed>> {
        let add = binary!(Lexed::Add, Self::Add, Val::parser());
        let sub = binary!(Lexed::Sub, Self::Sub, Val::parser());
        let op = choice((add.clone(), sub.clone())).map(Box::new);
        let r#if = binary!(Lexed::If, Self::If, op, Cmp::parser());
        let op = choice((r#if, add, sub));

        just(Lexed::Acc)
            .ignore_then(just(Lexed::Eq))
            .ignore_then(op)
    }

    fn parser_vec<'src>() -> impl Parser<'src, &'src [Lexed], Vec<Self>, Err<'src, Lexed>> {
        Self::parser()
            .repeated()
            .collect()
    }

    fn apply(&self, acc: isize) -> isize {
        match self {
            Self::Add(a, b) => a.get(acc) + b.get(acc),
            Self::Sub(a, b) => a.get(acc) - b.get(acc),
            Self::If(op, cmp) => if cmp.compare(acc) {
                op.apply(acc)
            } else {
                acc
            }
        }
    }

    fn apply_rev(&self, acc: &mut Possibilities) {
        match self {
            &Self::Add(a, b) => {
                match (a, b) {
                    (Val::Acc, Val::Int(b)) => acc.offset(|acc| acc - b),
                    (Val::Int(a), Val::Acc) => acc.offset(|acc| acc - a),
                    _ => unimplemented!("Not part of AOC input"),
                }
            }
            &Self::Sub(a, b) => {
                match (a, b) {
                    (Val::Acc, Val::Int(b)) => acc.offset(|acc| acc + b),
                    (Val::Int(a), Val::Acc) => acc.offset(|acc| a - acc),
                    _ => unimplemented!("Not part of AOC input"),
                }
            }
            Self::If(op, cmp) => {
                let mut new = acc.clone();
                op.apply_rev(&mut new);
                
                match *cmp {
                    Cmp::GT(Val::Acc, Val::Int(at))
                    | Cmp::LT(Val::Int(at), Val::Acc) => {
                        acc.truncate(at, false, false);
                        new.truncate(at, true, true);
                    }
                    Cmp::LT(Val::Acc, Val::Int(at))
                    | Cmp::GT(Val::Int(at), Val::Acc) => {
                        acc.truncate(at, true, false);
                        new.truncate(at, false, true);
                    }
                    _ => unimplemented!("Not part of AOC input"),
                }

                acc.combine(new);
            }
        }
    }

    fn run(ops: &[Self], start: isize) -> isize {
        let mut acc = start;
        for op in ops {
            acc = op.apply(acc);
        }
        acc
    }

    fn run_rev(ops: &[Self], end: isize) -> Possibilities {
        let mut acc = Possibilities::from(end);
        for op in ops.iter().rev() {
            op.apply_rev(&mut acc);
        }
        acc
    }
}

#[derive(Debug, Clone)]
struct Possibilities {
    ranges: VecDeque<Range<isize>>,
}

impl Possibilities {
    fn len(&self) -> usize {
        self.ranges.iter()
            .map(|r| r.len())
            .sum()
    }

    fn combine(&mut self, other: Self) {
        self.ranges.extend(other.ranges);
        self.sort_starts();
        self.merge_overlap();
    }

    fn sort_starts(&mut self) {
        self.ranges.make_contiguous()
            .sort_by(|a, b| a.start.cmp(&b.start));
    }

    fn merge_overlap(&mut self) {
        self.ranges = self.ranges.drain(..).coalesce(|lower, upper| {
            if lower.end >= upper.start {
                Ok(lower.start..lower.end.max(upper.end))
            } else {
                Err((lower, upper))
            }
        }).collect();
    }

    fn offset(&mut self, op: impl Fn(isize) -> isize) {
        for range in &mut self.ranges {
            range.start = op(range.start);
            range.end = op(range.end);
            if range.start > range.end {
                (range.start, range.end) = (range.end + 1, range.start + 1)
            }
        }
        self.sort_starts();
    }

    fn truncate(&mut self, at: isize, lower: bool, inclusive: bool) {
        let at = at + isize::from(lower == inclusive);

        if lower {
            while let Some(mut range) = self.ranges.pop_front() {
                if range.end > at {
                    range.start = range.start.max(at);
                    self.ranges.push_front(range);
                    break;
                }
            }
        } else {
            while let Some(mut range) = self.ranges.pop_back() {
                if range.start < at {
                    range.end = range.end.min(at);
                    self.ranges.push_back(range);
                    break;
                }
            }
        }
    }
}

impl From<isize> for Possibilities {
    fn from(value: isize) -> Self {
        Self {
            ranges: VecDeque::from([value..value+1]),
        }
    }
}

impl<const N: usize> From<[isize; N]> for Possibilities {
    fn from(value: [isize; N]) -> Self {
        let mut new = Self {
            ranges: value.iter()
                .map(|&val| val..val+1)
                .collect(),
        };
        new.sort_starts();
        new.merge_overlap();

        new
    }
}
