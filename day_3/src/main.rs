use std::{fs, ops::Add, path::Path};

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let part = match std::env::args().nth(2).unwrap_or_default().parse().unwrap_or_default() {
        2 => 2,
        _ => 1,
    };

    let grid = input.lines()
        .map(|line| {
            line.chars()
                .filter_map(|c| {
                    match c {
                        '#' => Some(true),
                        '.' => Some(false),
                        _ => None,
                    }
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let min_dim = grid.len().min(grid[0].len());

    fn get_tile(grid: &Vec<Vec<bool>>, pos: (usize, usize)) -> bool {
        let (x, y) = pos;
        let Some(row) = grid.get(y) else {
            return false;
        };
        let Some(&tile) = row.get(x) else {
            return false;
        };

        tile
    }

    let result = if part == 1 {
        let mut count = 0;
        for offset in 1..min_dim {
            for (y, row) in grid.iter().enumerate() {
                for (x, tile) in row.iter().enumerate() {
                    if !tile {
                        continue;
                    }
                    if !get_tile(&grid, (x + offset, y)) {
                        continue;
                    }
                    if !get_tile(&grid, (x, y + offset)) {
                        continue;
                    }
                    if !get_tile(&grid, (x + offset, y + offset)) {
                        continue;
                    }
                    count += 1;
                }
            }
        }
        count
    }
    else {
        fn add<T: Add<Output = T>>(a: (T, T), b: (T, T)) -> (T, T) {
            (a.0 + b.0, a.1 + b.1)
        }
        fn get_corner(pos: &(usize, usize), offset: &(isize, isize)) -> Option<(usize, usize)> {
            let (Some(x), Some(y)) = (offset.0.checked_add_unsigned(pos.0), offset.1.checked_add_unsigned(pos.1)) else {
                return None;
            };
            let (Ok(x), Ok(y)) = (x.try_into(), y.try_into()) else {
                return None;
            };

            Some((x, y))
        }
        fn get_tile_2(grid: &Vec<Vec<bool>>, pos: &(usize, usize), offset: &(isize, isize)) -> bool {
            let Some(corner) = get_corner(pos, offset) else {
                return false;
            };
            
            get_tile(&grid, corner)
        }

        let min_dim = min_dim as isize;
        let mut count = 0;
        for y_offset in 1..min_dim {
            for x_offset in -min_dim..=0 {
                let corner_1 = (x_offset, y_offset);
                let corner_2 = (y_offset, -x_offset);
                let corner_3 = add(corner_1, corner_2);

                for (y, row) in grid.iter().enumerate() {
                    for (x, tile) in row.iter().enumerate() {
                        if !tile {
                            continue;
                        }
                        let pos = (x, y);
                        if !get_tile_2(&grid, &pos, &corner_1) {
                            continue;
                        }
                        if !get_tile_2(&grid, &pos, &corner_2) {
                            continue;
                        }
                        if !get_tile_2(&grid, &pos, &corner_3) {
                            continue;
                        }
                        count += 1;
                    }
                }
            }
        }
        count
    };

    println!("{result}");
}
