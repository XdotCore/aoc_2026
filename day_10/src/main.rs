use std::{fs, path::Path, str::FromStr};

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
    distances: Vec<Vec<Option<usize>>>,
}

impl Board {
    fn sum_robot_distances(&self) -> usize {
        self.robots.iter()
            .map(|&(x, y)| self.distances[y][x].unwrap_or(0))
            .sum()
    }

    fn distance_sum(&self, tiles: &Vec<(usize, usize)>) -> usize {
        tiles.iter()
            .map(|&(x, y)| self.distances[y][x].unwrap())
            .sum()
    }

    fn move_in_dir(&self, tile: (usize, usize), dir: Direction) -> (usize, usize) {
        match dir.move_in_dir(tile) {
            Some(new) => {
                let (x, y) = new;
                match self.distances[y][x] {
                    Some(_) => new,
                    None => tile,
                }
            }
            None => tile,
        }
    }

    fn synced_distances(&self) -> usize {
        let mut robots = self.robots.clone();

        let mut steps = 0;
        while self.distance_sum(&robots) > 0 {
            steps += 1;

            self.print_with_robots(&robots);
            let mut a = String::new();
            _ = std::io::stdin().read_line(&mut a);

            robots = Direction::ALL.iter()
                .map(|&dir| {
                    let new = robots.iter()
                        .map(|&robot| self.move_in_dir(robot, dir))
                        .collect::<Vec<_>>();
                    (self.distance_sum(&new), new)
                })
                .min_by(|a, b| a.0.cmp(&b.0))
                .map(|(_, new)| new)
                .unwrap();
        }

        steps
    }

    #[allow(unused)]
    fn print_with_robots(&self, robots: &Vec<(usize, usize)>) {
        for y in 0..self.distances.len() {
            for x in 0..self.distances[y].len() {
                if robots.contains(&(x, y)) {
                    print!(" @  ");
                }
                else {
                    match self.distances[y][x] {
                        Some(distance) => print!("{distance: ^4}"),
                        None => print!("####"),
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

            for y in 0..tiles.len() {
                for x in 0..tiles[y].len() {
                    match tiles[y][x] {
                        Tile::Robot => &mut robots,
                        Tile::Shelter => &mut shelters,
                        _ => continue,
                    }.push((x, y))
                }
            }

            (robots, shelters)
        };

        fn get_neighboors_except(tiles: &Vec<Vec<Tile>>, pos: (usize, usize), except: (usize, usize)) -> Vec<(usize, usize)> {
            Direction::ALL.iter()
                .filter_map(|&dir| {
                    dir.move_in_dir(pos)
                        .filter(|&next| {
                            let (x, y) = next;
                            next != except && tiles[y][x] != Tile::Crystal
                        })
                })
                .collect()
        }

        fn all_from_shelter(distances: &mut Vec<Vec<Option<usize>>>, tiles: &Vec<Vec<Tile>>, shelter: (usize, usize)) {
            let mut curr_poses = vec![(shelter, get_neighboors_except(tiles, shelter, shelter))];

            let mut steps = 0;
            loop {
                steps += 1;
                let mut next_poses = Vec::new();

                for (curr_pos, n_poses) in curr_poses {
                    for n_pos in n_poses {
                        let (x, y) = n_pos;
                        distances[y][x] = Some(
                            distances[y][x]
                                .map(|distance| distance.min(steps))
                                .unwrap_or(steps)
                        );
                        next_poses.push((n_pos, get_neighboors_except(&tiles, n_pos, curr_pos)))
                    }
                }

                if next_poses.len() == 0 {
                    return;
                }

                curr_poses = next_poses;
            }
        }

        let mut distances = vec![vec![None; tiles[0].len()]; tiles.len()];
        for &shelter in &shelters {
            let (x, y) = shelter;
            distances[y][x] = Some(0);
            all_from_shelter(&mut distances, &tiles, shelter);
        }

        Self {
            robots,
            distances,
        }
    }
}

impl FromStr for Board {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(
            s.lines()
                .filter_map(|line| {
                    let row = line.chars()
                        .filter_map(|c| c.try_into().ok())
                        .collect::<Vec<_>>();

                    (!row.is_empty()).then_some(row)
                })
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
        self.mult_op(Board::synced_distances)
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
