use std::{collections::{HashMap, hash_map::Entry}, fs, path::Path};

use chumsky::{prelude::*, text::{ascii::ident, int}};
use ndarray::prelude::*;
use ndarray_linalg::*;

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    // step 1: parse
    let lines = parser().parse(input.as_str()).into_output().unwrap();
    let height = lines.len();
    
    let mut name_count = 0;
    let mut name_to_id = HashMap::new();
    macro_rules! resolve_name {
        ($name:expr) => {{
            match name_to_id.entry($name.to_string()) {
                Entry::Occupied(o) => *o.get(),
                Entry::Vacant(v) => {
                    let id = name_count;
                    name_count += 1;
                    v.insert(id);
                    id
                }
            }
        }};
    }

    let (coefficients, constants) = lines.iter().map(|line| {
        let id = resolve_name!(line.name);

        match line.constraint {
            Constraint::Location(x, y) => (vec![(id, 1)], (x, y)),
            Constraint::Offset(o, dx, dy) => {
                let id_o = resolve_name!(o);
                (vec![(id, 1), (id_o, -1)], (dx, dy))
            }
            Constraint::Between(a, b) => {
                let id_a = resolve_name!(a);
                let id_b = resolve_name!(b);
                (vec![(id, 2), (id_a, -1), (id_b, -1)], (0, 0))
            }
        }
    })
        .unzip::<_, _, Vec<_>, Vec<_>>();
    
    let width = name_count;

    // step 2: build matrices
    let mut matrix = Array::from_iter(
        coefficients.into_iter()
            .map(|coefs| {
                let mut row = vec![0.; width];

                for (id, coef) in coefs {
                    row[id] = coef as f64;
                }

                row
            })
            .flatten()
    )
        .into_shape_with_order((height, width))
        .unwrap();
    matrix.swap_axes(0, 1); // row to column form

    let (const_x, const_y) = constants.into_iter()
        .unzip::<_, _, Vec<_>, Vec<_>>();

    fn to_constant_array(vec: Vec<isize>) -> Array1<f64> {
        Array1::from_iter(vec.into_iter().map(|val| val as f64))
    }

    let const_x = to_constant_array(const_x);
    let const_y = to_constant_array(const_y);

    println!("matrix: {matrix:?}\nconst_x: {const_x}\nconst_y: {const_y}");
    
    // step 3: solve
    let matrix = matrix.factorize_into().unwrap();
    let xs = matrix.solve_into(const_x).unwrap();
    let xy = matrix.solve_into(const_y).unwrap();

    println!("xs: {xs:?}\nxy: {xy:?}");

    // not working :D
}

#[derive(Debug)]
struct Line<'src> {
    name: &'src str,
    constraint: Constraint<'src>,
}

#[derive(Debug)]
enum Constraint<'src> {
    Location(isize, isize),
    Offset(&'src str, isize, isize),
    Between(&'src str, &'src str),
}

type In<'src> = &'src str;
type Err<'src> = chumsky::extra::Err<EmptyErr>;

fn parser<'src>() -> impl Parser<'src, In<'src>, Vec<Line<'src>>, Err<'src>> {
    line()
        .repeated()
        .collect()
}

fn line<'src>() -> impl Parser<'src, In<'src>, Line<'src>, Err<'src>> {
    ident().padded()
        .then_ignore(just("is").padded())
        .then(constraint())
        .map(|(name, constraint)| Line {
            name,
            constraint,
        })
        .padded()
}

fn constraint<'src>() -> impl Parser<'src, In<'src>, Constraint<'src>, Err<'src>> {
    let at = just("at").padded()
        .ignore_then(point())
        .map(|(x, y)| Constraint::Location(x, y));

    let from = point()
        .then_ignore(just("from").padded())
        .then(ident())
        .map(|((dx, dy), name)| Constraint::Offset(name, dx, dy));

    let between = just("between")
        .padded()
        .ignore_then(ident().padded())
        .then_ignore(just("and").padded())
        .then(ident().padded())
        .map(|(a, b)| Constraint::Between(a, b));

    choice((at, from, between))
        .padded()
}

fn point<'src>() -> impl Parser<'src, In<'src>, (isize, isize), Err<'src>> {
    let int = choice((just("-"), just("+")))
        .or_not()
        .then::<&'src str, _>(int(10)) // type inference fails here
        .map(|(sign, magnitude)| {
            let sign = match sign {
                Some("-") => -1,
                _ => 1,
            };
            sign * magnitude.parse::<isize>().unwrap()
        });
    
    int.clone()
        .then_ignore(just(","))
        .then(int)
        .padded()
}
