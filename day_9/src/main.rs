use std::{fmt::Display, fs, path::Path, str::FromStr};

use colored::Colorize;
use enumflags2::{BitFlag, BitFlags, bitflags};

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let mut board = input.parse::<Board>().unwrap();
    let (part_1, part_2) = board.full_loop_2();
    println!("1: {part_1}, 2: {part_2}");
}

#[bitflags]
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Above,
    Below,
    Left,
    Right,
}

impl Direction {
    const fn connection(&self) -> Self {
        match self {
            Self::Above => Self::Below,
            Self::Below => Self::Above,
            Self::Left  => Self::Right,
            Self::Right => Self::Left,
        }
    }

    fn move_in_dir(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        Some(match self {
            Self::Above => (x, y.checked_sub(1)?),
            Self::Below => (x, y.checked_add(1)?),
            Self::Left  => (x.checked_sub(1)?, y),
            Self::Right => (x.checked_add(1)?, y),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tile(BitFlags<Direction>);

impl Tile {
    fn is_obstacle(&self) -> bool {
        self.0.is_empty()
    }

    fn is_repaired(&self) -> bool {
        self.0.len() == 2
    }

    fn is_ok(&self) -> bool {
        self.is_obstacle() || self.is_repaired()
    }

    fn connects(conn: &Option<Self>, dir: Direction) -> bool {
        matches!(conn, Some(conn) if conn.is_repaired() && conn.0.contains(dir))
    }

    fn blocks(conn: &Option<Self>, dir: Direction) -> bool {
        conn.is_none() || matches!(conn, Some(conn) if conn.is_ok() && !conn.0.contains(dir))
    }

    fn apply_constraints(&mut self, neighbors: NeighborIter) -> bool {
        if self.is_ok() {
            return false;
        }

        let mut traced = Tile(BitFlags::empty());
        let mut any_blocked = false;
        for(conn, (dir, conn_dir)) in neighbors {
            if Self::connects(&conn, conn_dir) {
                traced.0.insert(dir);
            }
            else if Self::blocks(&conn, conn_dir) && self.0.contains(dir) {
                self.0.remove(dir);
                any_blocked = true;
            }
        }
        if traced.is_repaired() {
            *self = traced;
            return true;
        }

        return any_blocked;
    }

    fn base_print_time(&self) -> usize {
        match self.0 {
            f if f == Direction::Above | Direction::Below => 2,
            f if f == Direction::Left | Direction::Right => 3,
            f if f == Direction::Above | Direction::Left => 13,
            f if f == Direction::Above | Direction::Right => 11,
            f if f == Direction::Below | Direction::Left => 7,
            f if f == Direction::Below | Direction::Right => 5,
            _ => 0,
        }
    }
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(Tile(match value {
            '#' => BitFlags::empty(),
            '.' => BitFlags::all(),
            '|' => Direction::Above | Direction::Below,
            '-' => Direction::Left | Direction::Right,
            'J' => Direction::Above | Direction::Left,
            'L' => Direction::Above | Direction::Right,
            '7' => Direction::Below | Direction::Left,
            'F' => Direction::Below | Direction::Right,
            _ => Err(())?,
        }))
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self.0 {
            f if f.is_empty() => '█',
            f if f == Direction::Above => '╵',
            f if f == Direction::Below => '╷',
            f if f == Direction::Left => '╴',
            f if f == Direction::Right => '╶',
            f if f == Direction::Above | Direction::Below => '│',
            f if f == Direction::Left | Direction::Right => '─',
            f if f == Direction::Above | Direction::Left => '┘',
            f if f == Direction::Above | Direction::Right => '└',
            f if f == Direction::Below | Direction::Left => '┐',
            f if f == Direction::Below | Direction::Right => '┌',
            f if f == Direction::Above | Direction::Below | Direction::Right => '├',
            f if f == Direction::Above | Direction::Below | Direction::Left => '┤',
            f if f == Direction::Below | Direction::Left | Direction::Right => '┬',
            f if f == Direction::Above | Direction::Left | Direction::Right => '┴',
            f if f == Direction::all() => '┼',
            _ => '.',
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Board {
    tiles: Vec<Vec<Tile>>,
}

impl Board {
    fn get(&self, x: usize, y: usize) -> Option<Tile> {
        self.tiles.get(y)
            .and_then(|row| row.get(x).copied())
    }

    fn get_in_dir(&self, x: usize, y: usize, dir: Direction) -> Option<((usize, usize), Tile)> {
        dir.move_in_dir(x, y)
            .and_then(|(x, y)| {
                self.get(x, y)
                    .map(|tile| ((x, y), tile))
            })
    }

    fn get_neighboors(&self, x: usize, y: usize) -> NeighborIter {
        let in_dir = |dir| {
            self.get_in_dir(x, y, dir)
                .map(|(_, tile)| tile)
        };

        NeighborIter::new(
            in_dir(Direction::Above),
            in_dir(Direction::Below),
            in_dir(Direction::Left),
            in_dir(Direction::Right),
        )
    }

    fn get_golden_neighboor(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        for dir in self.tiles[y][x].0 {
            let (g_x, g_y) = dir.move_in_dir(x, y).unwrap();
            if self.tiles[g_y][g_x].is_repaired() {
                return Some((g_x, g_y));
            }
        }
        None
    }

    fn get_golden_neighboor_of_green(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        if self.tiles[y][x].is_ok() {
            return None;
        }
        self.get_golden_neighboor(x, y)
    }

    fn is_all_golden(&self) -> bool {
        self.tiles.iter()
            .flatten()
            .all(Tile::is_ok)
    }

    fn repair_by_count(&mut self) {
        loop {
            let mut any_changed = false;

            for y in 0..self.tiles.len() {
                for x in 0..self.tiles[y].len() {
                    let neighbors = self.get_neighboors(x, y);
                    let tile = &mut self.tiles[y][x];
                    any_changed |= tile.apply_constraints(neighbors);
                }
            }

            if !any_changed {
                break;
            }
        }
    }

    /*fn full_loop(&mut self) {
        #[derive(Debug, Clone)]
        struct MetaTile {
            x: usize,
            y: usize,
            tile: Tile,
            possible: Tile,
            initial: Tile,
        }

        impl MetaTile {
            fn new(x: usize, y: usize, tile: Tile) -> Self {
                Self {
                    x, y,
                    tile: Tile(BitFlag::empty()),
                    possible: tile,
                    initial: tile,
                }
            }

            fn in_dir<'a>(&self, dir: Direction, board: &Vec<Vec<Self>>) -> Option<(usize, usize)> {
                dir.move_in_dir(self.x, self.y)
                    .and_then(|(x, y)| {
                        board.get(y)
                            .and_then(|row| row.get(x))
                    })
                    .filter(|tile| !tile.initial.is_obstacle())
                    .map(|tile| (tile.x, tile.y))
            }

            fn reset(&mut self) {
                self.tile = Tile(BitFlag::empty());
                self.possible = self.initial;
            }
        }

        let full_loop_count = self.tiles.iter()
            .flatten()
            .filter(|tile| !tile.is_obstacle())
            .count();

        let mut grid = self.tiles.iter().enumerate()
            .map(|(y, row)| {
                row.iter().enumerate()
                    .map(move |(x, &tile)| MetaTile::new(x, y, tile))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let (start_x, start_y) = {
            let start = grid.iter()
                .flatten()
                .find(|tile| !tile.possible.is_obstacle())
                .unwrap();
            (start.x, start.y)
        };

        let (mut current_x, mut current_y) = (start_x, start_y);
        let mut count = 1;

        println!("{full_loop_count}");

        let mut i = 0usize;
        loop {
            i += 1;

            const EVERY: usize = 1000000000;
            if i % EVERY == 0 {
                println!("i: {}B, count: {count}, full_loop_count: {full_loop_count}", i / EVERY);
            }

            /*let mut b = self.clone();
            b.tiles.iter_mut()
                .flatten()
                .zip(grid.iter().flatten())
                .for_each(|(tile, meta)| {
                    if (current_x, current_y) == (meta.x, meta.y) {
                        tile.0 = Direction::Test.into();
                    }
                    else {
                        *tile = meta.tile;
                    }
                });
            println!("{b}");

            let mut a = String::new();
            _ = std::io::stdin().read_line(&mut a);

            println!("{:?}", grid[current_y][current_x].tile.0);*/

            match grid[current_y][current_x].possible.0.iter().next() {
                Some(dir) => {
                    grid[current_y][current_x].possible.0.remove(dir);
                    grid[current_y][current_x].tile.0.insert(dir);
                    let next = grid[current_y][current_x].in_dir(dir, &grid);

                    if let Some((next_x, next_y)) = next && grid[next_y][next_x].possible.0.contains(dir.connection()) {
                        let closed_loop = (start_x, start_y) == (next_x, next_y);

                        if (closed_loop && count < full_loop_count) || !(closed_loop || grid[next_y][next_x].tile.0.is_empty()) {
                            grid[current_y][current_x].tile.0.remove(dir);
                            continue;
                        }

                        grid[next_y][next_x].tile.0.insert(dir.connection());

                        if closed_loop {
                            break;
                        }

                        count += 1;

                        grid[next_y][next_x].possible.0.remove(dir.connection());

                        (current_x, current_y) = (next_x, next_y);
                    }
                    else {
                        grid[current_y][current_x].tile.0.remove(dir);
                    }
                }
                None => {
                    count -= 1;
                    //println!("{:?}", grid[current_y][current_x].tile.0);
                    let back = grid[current_y][current_x].tile.0.exactly_one().unwrap();
                    let (back_x, back_y) = grid[current_y][current_x].in_dir(back, &grid).unwrap();
                    grid[back_y][back_x].tile.0.remove(back.connection());
                    grid[current_y][current_x].reset();
                    (current_x, current_y) = (back_x, back_y);
                }
            }
        }
        
        println!("i: {i}, count: {count}, full_loop_count: {full_loop_count}");

        debug_assert!(count == full_loop_count, "count: {count}, full_loop_count: {full_loop_count}");

        self.tiles.iter_mut()
            .flatten()
            .zip(grid.iter().flatten())
            .for_each(|(tile, meta)| {
                *tile = meta.tile
            });
    }*/

    fn full_loop_2(&mut self) -> (usize, usize) {
        self.repair_by_count();
        let part_1 = self.print_time();

        while !self.is_all_golden() {
            self.repair_by_loop();
            self.repair_by_count();
        }

        let part_2 = self.print_time();
        (part_1, part_2)
    }

    fn repair_by_loop(&mut self) {
        for y in 0..self.tiles.len() {
            for x in 0..self.tiles[y].len() {
                if let Some((g_x, g_y)) = self.get_golden_neighboor_of_green(x, y)
                    && let Some((g_x, g_y)) = self.follow_gold(g_x, g_y) {
                    for dir in self.tiles[y][x].0 {
                        let (n_x, n_y) = dir.move_in_dir(x, y).unwrap();
                        
                        if (g_x, g_y) == (n_x, n_y) {
                            self.tiles[y][x].0.remove(dir);
                            self.tiles[n_y][n_x].0.remove(dir.connection());
                        }
                    }
                }
            }
        }
    }

    fn follow_gold(&self, x: usize, y: usize) -> Option<(usize, usize)> {
        let (mut x, mut y, mut dir) = 'gold: {
            for dir in self.tiles[y][x].0 {
                if let Some((g_x, g_y)) = dir.move_in_dir(x, y)
                    && self.tiles[g_y][g_x].is_repaired() {
                    break 'gold (g_x, g_y, dir.connection());
                }
            }
            return None;
        };

        loop {
            if !self.tiles[y][x].is_ok() {
                return Some((x, y));
            }

            dir = (self.tiles[y][x].0 & !dir)
                .exactly_one()
                .unwrap();
            (x, y) = dir.move_in_dir(x, y)
                .unwrap();
            dir = dir.connection();
        }
    }

    #[allow(unused)]
    fn print_colors(&self) {
        let mut count_gold = 0;
        let mut count_green = 0;
        let mut count_black = 0;
        for (y, row) in self.tiles.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                if tile.is_ok() {
                    print!("{}", tile.to_string().as_str().black().on_yellow());
                    count_gold += 1;
                }
                else if self.get_golden_neighboor(x, y).is_some() {
                    print!("{}", tile.to_string().as_str().black().on_green());
                    count_green += 1;
                }
                else {
                    print!("{}", tile);
                    count_black += 1;
                }
            }
            println!();
        }
        println!("gold: {count_gold}, green: {count_green}, count_black: {count_black}");
    }

    fn print_time(&self) -> usize {
        self.tiles.iter().enumerate().map(|(y, row)| {
            row.iter().enumerate().map(move |(x, tile)| {
                let mult = 1 + y + 1000 * x;
                mult * tile.base_print_time()
            })
        })
            .flatten()
            .sum()
    }
}

impl FromStr for Board {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            tiles: s.lines()
                .filter_map(|line| {
                    let row = line.chars()
                        .filter_map(|c| c.try_into().ok())
                        .collect::<Vec<_>>();

                    (!row.is_empty()).then_some(row)
                })
                .collect()
        })
    }
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.tiles {
            for tile in row {
                write!(f, "{tile}")?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}

struct NeighborIter {
    neighbors: [Option<Tile>; 4],
    index: usize,
}

impl NeighborIter {
    fn new(above: Option<Tile>, below: Option<Tile>, left: Option<Tile>, right: Option<Tile>) -> Self {
        Self {
            neighbors: [above, below, left, right],
            index: 0,
        }
    }
}

impl Iterator for NeighborIter {
    type Item = (Option<Tile>, (Direction, Direction));

    fn next(&mut self) -> Option<Self::Item> {
        const ITER: [(Direction, Direction); 4] = [
            (Direction::Above, Direction::Above.connection()),
            (Direction::Below, Direction::Below.connection()),
            (Direction::Left, Direction::Left.connection()),
            (Direction::Right, Direction::Right.connection()),
        ];
        
        if self.index < 4 {
            let result = (self.neighbors[self.index], ITER[self.index]);
            self.index += 1;
            Some(result)
        }
        else {
            None
        }
    }
}
