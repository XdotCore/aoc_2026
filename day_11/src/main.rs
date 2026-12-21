use std::{collections::HashSet, fs, path::Path};

use chumsky::prelude::*;
use enum_display::EnumDisplay;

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

    fn apply_rev(&self, acc: isize) -> HashSet<isize> {
        match self {
            &Self::Add(a, b) => {
                HashSet::from([match (a, b) {
                    (Val::Acc, Val::Int(b)) => acc - b,
                    (Val::Int(a), Val::Acc) => acc - a,
                    _ => unimplemented!("Not part of AOC input"),
                }])
            }
            &Self::Sub(a, b) => {
                HashSet::from([match (a, b) {
                    (Val::Acc, Val::Int(b)) => acc + b,
                    (Val::Int(a), Val::Acc) => a - acc,
                    _ => unimplemented!("Not part of AOC input"),
                }])
            }
            Self::If(op, cmp) => {
                let mut new = HashSet::new();
                let new_acc = match op.apply_rev(acc).iter().next() {
                    Some(&new) => new,
                    None => unimplemented!("Nested ifs not part of AOC input"),
                };

                if cmp.compare(new_acc) {
                    new.insert(new_acc);
                }
                if !cmp.compare(acc) {
                    new.insert(acc);
                }

                new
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

    fn run_rev(ops: &[Self], end: isize) -> HashSet<isize> {
        let count = ops.len();
        let mut acc = HashSet::from([end]);
        println!("acc.len() == {}", acc.len());
        for (i, op) in ops.iter().rev().enumerate() {
            let mut new_acc = HashSet::new();

            for acc in acc {
                new_acc.extend(op.apply_rev(acc));
            }

            acc = new_acc;
            println!("{i}/{count}: acc.len() == {}", acc.len());
        }
        acc
    }
}
