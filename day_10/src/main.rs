use std::{fs, path::Path, str::FromStr};

use pathfinding::prelude::*;

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let board = input.parse::<MegaBoard>().unwrap();
    let part_1 = board.mult_sum_robot_distances();
    let part_2 = board.mult_synced_distances();
    println!("1: {part_1}, 2: {part_2}");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Above,
    Below,
    Left,
    Right,
}

impl Direction {
    const ALL: [Self; 4] = [Direction::Above, Direction::Below, Direction::Left, Direction::Right];

    fn move_in_dir(&self, pos: (usize, usize)) -> Option<(usize, usize)> {
        let (x, y) = pos;
        Some(match self {
            Self::Above => (x, y.checked_sub(1)?),
            Self::Below => (x, y.checked_add(1)?),
            Self::Left  => (x.checked_sub(1)?, y),
            Self::Right => (x.checked_add(1)?, y),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '.' => Self::Path,
            '#' => Self::Crystal,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => Err(())?,
        })
    }
}

struct Board {
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
    paths: Vec<Vec<bool>>,
}

impl Board {
    fn move_in_dir(&self, tile: (usize, usize), dir: Direction) -> (usize, usize) {
        dir.move_in_dir(tile)
            .and_then(|(x, y)| self.paths[y][x].then_some((x, y)))
            .unwrap_or(tile)
    }

    fn sum_robot_distances(&self) -> usize {
        let distances = self.shelters.iter()
            .fold(vec![vec![None; self.paths[0].len()]; self.paths.len()], |mut distances, shelter| {
                let mut current_poses = vec![*shelter];
                let mut steps = 0;

                while current_poses.len() > 0 {
                    steps += 1;
                    
                    current_poses = current_poses.iter()
                        .map(|&current_pos| Direction::ALL.iter()
                            .map(move |&dir| self.move_in_dir(current_pos, dir))
                            .filter(move |&new| new != current_pos)
                            .filter(|&(x, y)| steps < distances[y][x].unwrap_or(usize::MAX)))
                        .flatten()
                        .collect();

                    for &(x, y) in &current_poses {
                        distances[y][x] = Some(steps);
                    }
                }

                distances
            });

        self.robots.iter()
            .map(|&(x, y)| distances[y][x].unwrap_or(0))
            .sum()
    }

    fn synced_distance(&self) -> usize {
        let min_path = bfs(
            &self.robots,
            |robots| {
                Direction::ALL.iter()
                    .map(|&dir| robots.iter()
                        .map(|&robot| self.move_in_dir(robot, dir))
                        .collect()
                    )
                    .filter(|new| new != robots)
                    .collect::<Vec<_>>()
            },
            |robots| {
                *robots == self.shelters
            });
        
        min_path.map(|mp| mp.len() - 1)
            .unwrap_or(0)
    }

    #[allow(unused)]
    fn print_with_robots(&self, robots: &Vec<(usize, usize)>) {
        for y in 0..self.paths.len() {
            for x in 0..self.paths[y].len() {
                if robots.contains(&(x, y)) {
                    print!("@");
                }
                else {
                    match self.paths[y][x] {
                        true => print!(" "),
                        false => print!("#"),
                    }
                }
            }
            println!()
        }
    }
}

impl From<Vec<Vec<Tile>>> for Board {
    fn from(tiles: Vec<Vec<Tile>>) -> Self {
        let (robots, shelters) = {
            let mut robots = Vec::new();
            let mut shelters = Vec::new();

            for (y, row) in tiles.iter().enumerate() {
                for (x, tile) in row.iter().enumerate() {
                    match tile {
                        Tile::Robot => &mut robots,
                        Tile::Shelter => &mut shelters,
                        _ => continue,
                    }.push((x, y))
                }
            }

            (robots, shelters)
        };

        let paths = tiles.iter()
            .map(|row| row.iter()
                .map(|&tile| tile != Tile::Crystal)
                .collect())
            .collect();

        Self {
            robots,
            shelters,
            paths,
        }
    }
}

impl FromStr for Board {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(
            s.lines()
                .map(|line| line.chars()
                    .filter_map(|c| c.try_into().ok())
                    .collect::<Vec<_>>())
                .filter(|row| !row.is_empty())
                .collect::<Vec<_>>()
                .into()
        )
    }
}

struct MegaBoard {
    boards: Vec<Board>,
}

impl MegaBoard {
    fn mult_sum_robot_distances(&self) -> usize {
        self.mult_op(Board::sum_robot_distances)
    }

    fn mult_synced_distances(&self) -> usize {
        self.mult_op(Board::synced_distance)
    }

    fn mult_op(&self, op: fn (&Board) -> usize) -> usize {
        self.boards.iter()
            .map(op)
            .reduce(|mult, val| mult * val)
            .unwrap()
    }
}

impl FromStr for MegaBoard {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self {
            boards: s.split("\n\n")
                .map(|b| b.parse::<Board>())
                .collect::<Result<_, _>>()?
        })
    }
}
