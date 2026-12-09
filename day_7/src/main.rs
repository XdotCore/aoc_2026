use std::{collections::{HashMap, hash_map::Entry}, fs, ops::{Index, IndexMut}, path::Path};

const SHOVEL: &'static str = "SHOVEL";
const X: &'static str = "X";

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let mut nodes = HashMap::<NodeId, Node>::new();

    // macros instead of closures to get around mutability rules
    macro_rules! add_con {
        ($id:expr, $constraint:expr) => {{
            nodes.get_mut(&$id).unwrap().cons.push($constraint);
        }};
    }

    let mut curr_id = NodeId::ZERO;
    let mut name_to_id = HashMap::new();

    macro_rules! resolve_name {
        ($name:expr) => {{
            let id = match name_to_id.entry($name.to_string()) {
                Entry::Occupied(o) => *o.get(),
                Entry::Vacant(v) => {
                    let id = curr_id.next();
                    nodes.insert(id, Default::default());
                    v.insert(id);
                    id
                }
            };

            id
        }};
    }

    let (shovel, x) = {
        let mut shovel = None;
        let mut x = None;

        // step 1: parse initial node state
        for line in input.lines() {
            let mut words = line.split_whitespace().peekable();

            let Some(name) = words.next() else {
                continue;
            };
            let id = resolve_name!(name);
            
            let mut test_wanted_names = |name: &str, id: NodeId| {
                if shovel.is_none() && name == SHOVEL {
                    shovel = Some(id);
                }
                else if x.is_none() && name == X {
                    x = Some(id);
                }
            };

            test_wanted_names(name, id);

            fn parse_2_ints(text: &str) -> Pos {
                let mut pair = text.split(",");
                (pair.next().unwrap().parse().unwrap(), pair.next().unwrap().parse().unwrap())
            }

            macro_rules! name {
                () => {{
                    let name = words.next().unwrap();
                    (name, resolve_name!(name))
                }};
            }
            macro_rules! point { () => {{ parse_2_ints(words.next().unwrap()) }}; }
            macro_rules! ignore { () => {{ _ = words.next(); }}; }
            macro_rules! peek_char { () => {{  words.peek().unwrap().chars().nth(0).unwrap() }}; }

            /* is */ ignore!();
            match peek_char!() {
                'a' => {
                    /* at */ ignore!();
                    let (x, y) = point!();
                    
                    add_con!(id, Constraint::Location((x, y)));
                }
                'b' => {
                    /* between */ ignore!();
                    let (name_a, a) = name!();
                    /* and */ ignore!();
                    let (name_b, b) = name!();

                    test_wanted_names(name_a, a);
                    test_wanted_names(name_b, b);

                    /*for (a, b) in [(a, b), (b, a)] {
                        let middle = id;
                        add_con!(a, Constraint::IBetween(middle, b));
                    }*/

                    add_con!(id, Constraint::Between(a, b));
                }
                _ => {
                    let (dx, dy) = point!();
                    /* from */ ignore!();
                    let (name_o, o) = name!();

                    test_wanted_names(name_o, o);

                    //add_con!(o, Constraint::IOffset(id, dx, dy));
                    add_con!(id, Constraint::Offset(o, dx, dy));
                }
            };
        }

        (shovel, x)
    };

    let no_shovel = shovel.is_none();
    let no_x = x.is_none();

    if no_shovel && no_x {
        println!("did not find any target.");
        return;
    }

    /*// step 2: repeated cached solver
    let (shovel_pos, x_pos) = 'sol: {
        let mut cached_poses = HashMap::<NodeId, Pos>::new();

        let mut cached_ids = Vec::<NodeId>::new();
        loop {
            // solve all that can be solved
            for (&id, node) in &nodes {
                if let Some(pos) = node.calculate(&cached_poses) {
                    cached_poses.insert(id, pos);
                    cached_ids.push(id);
                }
            }

            // check if our targets have been solved
            let shovel_pos = shovel.map(|s| cached_poses.get(&s)).flatten().copied();
            println!("shovel_pos: {shovel_pos:?}");
            let x_pos = x.map(|x| cached_poses.get(&x)).flatten().copied();
            println!("x_pos: {x_pos:?}");
            if no_shovel && x_pos.is_some() {
                break 'sol (None, x_pos);
            }
            else if no_x && shovel_pos.is_some() {
                break 'sol (shovel_pos, None);
            }
            else if shovel_pos.is_some() && x_pos.is_some() {
                break 'sol (shovel_pos, x_pos);
            }

            let mut visited = HashSet::<NodeId>::new();
            let mut rec = VecDeque::<(usize, NodeId)>::new();
            rec.push_back((0, x.unwrap()));
            let mut max_depth = 0;
            while let Some((depth, id)) = rec.pop_front() {
                if depth > max_depth {
                    max_depth = depth
                }
                print!("{depth: <width$}", width = depth + 4);

                let node = match nodes.get(&id) {
                    Some(node) => node,
                    None => {
                        print!("removed");

                        if let Some(&(x, y)) = cached_poses.get(&id) {
                            println!(" {x},{y}");
                        }
                        else {
                            println!(" no cached");
                        }
                        continue;
                    }
                };
                print!("{}", node.name);

                if let Some(&(x, y)) = cached_poses.get(&id) {
                    println!(" {x},{y}");
                    continue;
                }

                let mut new = VecDeque::<(usize, NodeId)>::new();
                for &constraint in &node.cons {
                    match constraint {
                        Constraint::Location(_) => print!(" l"),
                        Constraint::Offset(o, _, _) => {
                            print!(" o");
                            new.push_back((depth + 1, o));
                        }
                        Constraint::IOffset(o, _, _) => {
                            print!(" io");
                            new.push_back((depth + 1, o));
                        }
                        Constraint::Between(_a, _b) => {
                            print!(" b");
                            new.push_back((depth + 1, _a));
                            new.push_back((depth + 1, _b));
                        }
                        Constraint::IBetween(_a, _b) => {
                            print!(" ib");
                            new.push_back((depth + 1, _a));
                            new.push_back((depth + 1, _b));
                        }
                    }
                }
                println!();

                if visited.insert(id) {
                    for &new in new.iter().rev() {
                        rec.push_front(new);
                    }
                }
            }
            println!("max_depth: {max_depth}");

            if cached_ids.len() == 0 {
                println!("ran out of cached values...");
                return;
            }

            // remove solved nodes from being solved again
            for id in &cached_ids {
                nodes.remove(id);
            }

            cached_ids.clear();
        }
    };*/

    // step 2: matrix solver
    let (shovel_pos, x_pos) = {
        // step 2a: form matrix
        let node_count = nodes.len();
        let width = node_count + 1;

        let rows = nodes.iter()
            .map(|(&id, node)| node.to_rows(id, width))
            .into_iter()
            .flatten()
            .collect();

        let mut matrix = Matrix::new(width, rows);

        while !matrix.is_echelon() {
            matrix.step();
        }

        let mut shovel_pos = None;
        let mut x_pos = None;

        matrix.get_values(&mut [(shovel, &mut shovel_pos), (x, &mut x_pos)]);

        (shovel_pos, x_pos)
    };

    if let Some((x, y)) = shovel_pos {
        print!("shovel: {x},{y}, ");
    } else {
        print!("shovel: not found, ");
    }

    if let Some((x, y)) = x_pos {
        println!("x: {x},{y}");
    } else {
        println!("x: not found");
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct NodeId(usize);

impl<T> Index<NodeId> for Vec<T> {
    type Output = T;

    fn index(&self, index: NodeId) -> &Self::Output {
        &self[index.0]
    }
}

impl<T> IndexMut<NodeId> for Vec<T> {
    fn index_mut(&mut self, index: NodeId) -> &mut Self::Output {
        &mut self[index.0]
    }
}

impl NodeId {
    const ZERO: Self = Self(0);

    fn next(&mut self) -> Self {
        let this = *self;
        self.0 += 1;
        this
    }
}

type Pos = (isize, isize);

#[derive(Debug, Clone, Default)]
struct Node {
    cons: Vec<Constraint>,
}

impl Node {
    fn to_rows(&self, id: NodeId, width: usize) -> Vec<Row> {
        self.cons.iter()
            .map(|con| con.to_row(id, width))
            .collect()
    }

    /*fn calculate(&self, cached: &HashMap<NodeId, Pos>) -> Option<Pos> {
        self.cons.iter()
            .map(|c| c.apply(cached))
            .reduce(Option::or)
            .flatten()
    }*/
}

#[derive(Debug, Clone, Copy)]
enum Constraint {
    Location(Pos),
    Offset(NodeId, isize, isize),
    Between(NodeId, NodeId),
    //IOffset(NodeId, isize, isize),
    //IBetween(NodeId, NodeId),
}

impl Constraint {
    fn to_row(&self, id: NodeId, width: usize) -> Row {
        let mut cells = vec![0; width + 1];
        let const_col_x = width - 1;
        let const_col_y = width;

        match *self {
            Self::Location((x, y)) => {
                cells[id] = 1;
                cells[const_col_x] = x;
                cells[const_col_y] = y;
            }
            Self::Offset(o, dx, dy) => {
                cells[id] = 1;
                cells[o] = -1;
                cells[const_col_x] = dx;
                cells[const_col_y] = dy;
            }
            Self::Between(a, b) => {
                cells[id] = 2;
                cells[a] = -1;
                cells[b] = -1;
            }
        }

        Row::new(width, cells)
    }

    /*fn apply(&self, cached: &HashMap<NodeId, Pos>) -> Option<Pos> {
        let read_cache = |id: NodeId| cached.get(&id);

        Some(match *self {
            Self::Location(pos) => pos,
            Self::Offset(id, dx, dy) => {
                let (x, y) = read_cache(id)?;
                (x + dx, y + dy)
            }
            Self::Between(a, b) => {
                let (xa, ya) = read_cache(a)?;
                let (xb, yb) = read_cache(b)?;
                ((xa + xb) / 2, (ya + yb) / 2)
            }
            Self::IOffset(id, dx, dy) => {
                let (x, y) = read_cache(id)?;
                (x - dx, y - dy)
            }
            Self::IBetween(middle, b) => {
                let (middle_x, middle_y) = read_cache(middle)?;
                let (xb, yb) = read_cache(b)?;

                (2 * middle_x - xb, 2 * middle_y - yb)
            }
        })
    }*/
}

#[derive(Debug)]
struct Row {
    width: usize,
    front: usize,
    cells: Vec<isize>,
}

impl Row {
    fn new(width: usize, cells: Vec<isize>) -> Self {
        let mut new = Self {
            width: width + 1,
            front: 0,
            cells
        };
        new.resolve_front();
        new
    }

    fn apply_step(&mut self, other: &Self) {
        let pivot = other.front;

        if self.cells[pivot] == 0 {
            return;
        }

        // gcd and lcm modified from https://rustp.org/number-theory/lcm/
        fn gcd(mut a: isize, mut b: isize) -> isize {
            if a == b {
                return a;
            }
            if b > a {
                (a, b) = (b, a);
            }
            while b > 0 {
                (a, b) = (b, a % b);
            }
            a
        }
        fn lcm(a: isize, b: isize) -> isize {
            a * b / gcd(a, b)
        }

        let pivot_o = other.cells[pivot];
        let pivot_s = self.cells[pivot];

        let lcm = lcm(pivot_o.abs(), pivot_s.abs());
        let mult_o = lcm / pivot_o;
        let mult_s = -lcm / pivot_s;

        self.cells.iter_mut()
            .for_each(|cell| *cell *= mult_s);

        for i in pivot..self.width {
            self.cells[i] += other.cells[i] * mult_o;
        }

        debug_assert_eq!(self.cells[pivot], 0);

        self.resolve_front();
    }

    fn resolve_front(&mut self) {
        self.front = self.cells.iter()
            .enumerate()
            .find_map(|(i, &cell)| match cell {
                0 => None,
                _ => Some(i),
            })
            .unwrap_or(self.width - 1);
    }

    fn get_front_cell(&self) -> isize {
        self.cells[self.front]
    }

    fn get_constants(&self) -> (isize, isize) {
        (self.cells[self.width - 2], self.cells[self.width - 1])
    }

    fn is_zero(&self) -> bool {
        self.front == self.width - 1
    }

    fn get_value(&self) -> Option<(isize, isize)> {
        for i in self.front + 1..self.width - 2 {
            if self.cells[i] != 0 {
                return None; // unsolvable
            }
        }

        let (x, y) = self.get_constants();
        let coef = self.get_front_cell();
        Some((x / coef, y / coef))
    }
}

#[derive(Debug)]
struct Matrix {
    width: usize,
    front: usize,
    rows: Vec<Row>,
}

impl Matrix {
    fn new(width: usize, rows: Vec<Row>) -> Self {
        let mut new = Self {
            width,
            front: 0,
            rows,
        };

        new.trim_zeros();
        new.sort_by_front();

        new.front = new.rows[0].front;

        new
    }

    fn step(&mut self) {
        let front = self.front;
        self.front += 1;

        let Some(i) = self.rows.iter().position(|row| row.front == front) else {
            return;
        };

        let (before, rest) = self.rows.split_at_mut(i);
        let (pivot, after) = rest.split_at_mut(1);

        let pivot = &pivot[0];

        for row in before.iter_mut().chain(after.iter_mut()) {
            row.apply_step(pivot);
        }

        self.trim_zeros();
        self.sort_by_front();
    }

    fn get_values(&mut self, ids: &mut [(Option<NodeId>, &mut Option<(isize, isize)>)]) {
        for (_, result) in ids.iter_mut() {
            **result = None;
        }

        for row in self.rows.iter().rev() {
            if let Some(value) = row.get_value() {
                let id = NodeId(row.front);

                for (id_r, result) in ids.iter_mut() {
                    let r = id_r.filter(|&id_r| id_r == id)
                        .map(|_| value);

                    if let Some(r) = r {
                        **result = Some(r);
                    }
                }
            }

            // when all the results are gotten, no need to keep evaluating
            if ids.iter().all(|(id , result)| id.is_some() == result.is_some()) {
                break;
            }
        }
    }

    fn trim_zeros(&mut self) {
        self.rows.retain(|row| !row.is_zero());
    }

    fn sort_by_front(&mut self) {
        self.rows.sort_by(|a, b| a.front.cmp(&b.front));
    }

    fn is_echelon(&self) -> bool {
        self.front == self.width
    }
}
