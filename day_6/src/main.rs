use std::{fmt::Display, fs, num::NonZeroUsize, ops::{Index, IndexMut}, path::Path, str::FromStr};

const MAX_NODE_ID: usize = 3000;

fn main() {
    let input = std::env::args().nth(1).unwrap();
    let input = Path::new(&input);
    let input = fs::read_to_string(input).unwrap();

    let mut connections = [Node::default(); MAX_NODE_ID];
    let mut count = 0usize;

    // less bad parsing code :D
    for line in input.lines() {
        let mut parts = line.split('-');

        let node_id = parts.next()
            .unwrap()
            .parse::<NodeId>()
            .unwrap();

        let conns = parts.next()
            .unwrap()
            .split(',')
            .map(|conn| conn.parse().unwrap());

        for conn in conns {
            for (a, b) in [(node_id, conn), (conn, node_id)] {
                if connections[a].num_conns == 0 {
                    count += 1;
                }
                connections[a].add_connection(b);
            }
        }
    }

    let width = count.isqrt();
    let middle = (width - 1) / 2;

    let (corner, _) = connections.iter().enumerate().find(|&(_, node)| node.is_corner()).unwrap();
    
    // old part 1 solution (broken because I changed uncommented stuff)
    /*// part 1, step 1: follow edge from corner to middle edge
    let (col_1, col_2) = {
        let (mut prev_i, mut prev) = corner;
        let (mut curr_i, mut curr) = corner;
        for _ in 0..middle {
            for conn in curr.conn_iter() {
                // don't go backwards
                if conn == prev_i {
                    continue;
                }
                let candidate = &connections[conn];
                if candidate.is_edge() {
                    (prev_i, prev) = (curr_i, curr);
                    (curr_i, curr) = (conn, candidate);
                    break;
                }
            }
        }

        ((prev_i, prev), (curr_i, curr))
    };

    // part 1, step 2: use 2 columns to keep direction while stepping down to center
    let center = {
        let ((mut prev_1_i, _), (mut prev_2_i, _)) = (col_1, col_2);
        let ((mut curr_1_i, mut curr_1), (mut curr_2_i, mut curr_2)) = (col_1, col_2);
        for _ in 0..middle {
            for conn_1 in curr_1.conn_iter() {
                // don't go backwards
                if conn_1 == prev_1_i || conn_1 == curr_2_i {
                    continue;
                }

                for conn_2 in curr_2.conn_iter() {
                    // don't go backwards
                    if conn_2 == prev_2_i || conn_2 == curr_1_i {
                        continue;
                    }

                    let candidate_1 = &connections[conn_1];
                    let candidate_2 = &connections[conn_2];
                    if candidate_1.has_connection(conn_2) {
                        (prev_1_i, prev_2_i) = (curr_1_i, curr_2_i);
                        (curr_1_i, curr_1, curr_2_i, curr_2) = (conn_1, candidate_1, conn_2, candidate_2);
                        break;
                    }
                }
            }
        }

        curr_2_i
    };*/

    // new part 1 solution
    let center = walk_diagonal(&connections, corner.into(), middle);

    // part 2, step 1: find 1 coord in relation anchors
    const ID_ANCHORS: [(isize, isize); 3] = [(47, 30), (29, 59), (56, 35)];
    // have to do this manually because rust hates me in this one instance
    const LIGHT_ID: NodeId = NodeId(Some(NonZeroUsize::new(2026).unwrap()));

    // part 2, step 1a: walk the diagonal to the edge from 1
    let (edge_1, steps_x) = walk_to_edge(&connections, 1.into());

    // part 2, step 1b: find all 4 corners and their distances to 1
    let edge_11 = connections[edge_1].conn_iter().find(|&c| {
        let node = &connections[c];
        node.is_edge() || node.is_corner()
    }).unwrap();
    
    let (steps_y, corner_11, corner_11_from) = walk_edge_to_corner(&connections, edge_1, edge_11);

    // loop around to find the other corners
    let (corner_12, corner_13, corner_14) = 'ocs: {
        let mut corner_2 = NodeId::NONE;
        let mut corner_3 = NodeId::NONE;
        let mut corner_prev = corner_11;
        let mut corner_prev_from = corner_11_from;
        loop {
            let direction = connections[corner_prev].conn_iter().filter(|&c| c != corner_prev_from).next().unwrap();
            let (_, corner, corner_from) = walk_edge_to_corner(&connections, corner_prev, direction);

            if corner_2 == NodeId::NONE {
                corner_2 = corner;
            }
            else if corner_3 == NodeId::NONE {
                corner_3 = corner;
            }
            else {
                break 'ocs (corner_2, corner_3, corner);
            }

            corner_prev = corner;
            corner_prev_from = corner_from;
        }
    };

    let pos_1_to_corners = {
        let x = steps_x.cast_signed();
        let y = steps_y.cast_signed();
        let width = width.cast_signed();
        let (x1, x2) = (x, (x - width + 1).abs());
        let (y1, y2) = (y, (y - width + 1).abs());
        [
            (corner_11, (x1, y1)),
            (corner_12, (x2, y1)),
            (corner_13, (x2, y2)),
            (corner_14, (x1, y2)),
        ]
    };
    println!("{pos_1_to_corners:?}");

    // part 2, step 1c: walk to 2 corners from 2
    let (edge_2, steps_x) = walk_to_edge(&connections, 2.into());
    let edge_21 = connections[edge_2].conn_iter().find(|&c| {
        let node = &connections[c];
        node.is_edge() || node.is_corner()
    }).unwrap();
    
    let (steps_y, corner_21, corner_21_from) = walk_edge_to_corner(&connections, edge_2, edge_21);

    // find the second connected corner
    let corner_22 = {
        let direction = connections[corner_21].conn_iter().filter(|&c| c != corner_21_from).next().unwrap();
        let (_, corner, _) = walk_edge_to_corner(&connections, corner_21, direction);
        corner
    };

    // part 2, step 2: find the orientation to that corner
    let ring = [
        (pos_1_to_corners[0], pos_1_to_corners[1]),
        (pos_1_to_corners[1], pos_1_to_corners[2]),
        (pos_1_to_corners[2], pos_1_to_corners[3]),
        (pos_1_to_corners[3], pos_1_to_corners[0]),
    ];
    let (orient_corner, corner_pos) = 'orient: {
        let x = steps_x.cast_signed();
        let y = steps_y.cast_signed();
        for (corner_i, ((corner_11, corner_11_to_1), (corner_12, _))) in ring.iter().copied().enumerate() {
            if corner_11 == corner_21 {
                // test for swap
                let mut corner_to_2 = if corner_12 != corner_22 {
                    (y, x) // swapped
                }
                else {
                    (x, y)
                };

                let pos_2_to_corners = {
                    let width = width.cast_signed();
                    let (x1, x2) = (x, (x - width + 1).abs());
                    let (y1, y2) = (y, (y - width + 1).abs());
                    [
                        (x1, y1),
                        (x2, y1),
                        (x2, y2),
                        (x1, y2),
                    ]
                };

                fn add(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
                    (a.0 + b.0, a.1 + b.1)
                }

                fn sub(a: (isize, isize), b: (isize, isize)) -> (isize, isize) {
                    (a.0 - b.0, a.1 + b.1)
                }
                
                for (&(corner, corner_to_1), corner_to_2) in pos_1_to_corners.iter().skip(corner_i).chain(pos_1_to_corners.iter().take(corner_i)).zip(pos_2_to_corners) {
                    let corner_to_1_inv = (corner_to_1.1, corner_to_1.0);
                    let corner_to_2_inv = (corner_to_2.1, corner_to_2.0);
                    println!("corner: {corner}, corner_to_1: {corner_to_1:?}, corner_to_1_inv: {corner_to_1_inv:?}, corner_to_2: {corner_to_2:?}, corner_to_2_inv: {corner_to_2_inv:?}");

                    let (anchor_1, anchor_2) = (ID_ANCHORS[0], ID_ANCHORS[1]);

                    let corner_pos = sub(anchor_1, corner_to_1);
                    println!("a: {:?}", add(corner_pos, corner_to_2));
                    if add(corner_pos, corner_to_2) == anchor_2 {
                        break 'orient (corner, corner_pos);
                    }
                    let corner_pos = sub(anchor_1, corner_to_1_inv);
                    println!("b: {:?}", add(corner_pos, corner_to_2_inv));
                    if add(corner_pos, corner_to_2_inv) == anchor_2 {
                        break 'orient (corner, corner_pos);
                    }
                }
            }
        }
        panic!("didn't find orientation")
    };
    println!("{orient_corner}, {corner_pos:?}");

    // part 2, step 3: find wanted light in offset from that corner

    // finished
    println!("a: {center}");
    
    // for debugging (probably broken for the same reason)
    /*let mut grid = (0..width).map(|_| (0..width).map(|_| 0).collect::<Vec<_>>()).collect::<Vec<_>>();
    for y in 0..width {
        for x in 0..width {
            if x == 0 && y == 0 {
                grid[0][0] = corner.0;
            }
            else if x == 0 && y == 1 {
                grid[1][0] = corner.1.conns[0].unwrap().get();
            }
            else if x == 1 && y == 0 {
                grid[0][1] = corner.1.conns[1].unwrap().get();
            }
            else {
                if y == 0 {
                    let checker = &connections[grid[0][x - 1]];
                    let prev_i = grid[0][x - 2];
                    for conn in checker.conn_iter() {
                        let c = &connections[conn];
                        if conn != prev_i && (c.is_edge() || c.is_corner()) {
                            grid[y][x] = conn;
                        }
                    }
                }
                else if x == 0 {
                    let checker = &connections[grid[y - 1][0]];
                    let prev_i = grid[y - 2][0];
                    for conn in checker.conn_iter() {
                        let c = &connections[conn];
                        if conn != prev_i && (c.is_edge() || c.is_corner()) {
                            grid[y][x] = conn;
                        }
                    }
                }
                else {
                    let checker_a = &connections[grid[y][x - 1]];
                    let checker_b = &connections[grid[y - 1][x]];
                    let prev_i = grid[y - 1][x - 1];

                    for conn in checker_a.conn_iter() {
                        if conn != prev_i && checker_b.has_connection(conn) {
                            grid[y][x] = conn;
                        }
                    }
                }
            }
        }
    }

    let mut out = String::new();
    for (y, line) in grid.iter().enumerate() {
        for (x, node) in line.iter().enumerate() {
            out += &format!("{node: ^4}");
            if x < width - 1 {
                out += "--"
            }
        }
        out += "\n";
        if y < width - 1 {
            for _ in 0..width {
                out += " |    ";
            }
            out += "\n";
        }
    }
    println!("{out}");*/
}

// walks from a corner total_steps amount of steps along its diagonal
// returns the node id that it lands on
fn walk_diagonal(connections: &[Node; MAX_NODE_ID], corner: NodeId, total_steps: usize) -> NodeId {
    let mut node_id = corner;

    let mut direction = {
        let node = &connections[node_id];
        (node.conns[0], node.conns[1])
    };

    let mut steps = 0;

    // loop until the stop condition breaks the loop
    loop {
        // find the next node in the walk
        for conn in connections[direction.0].conn_iter() {
            if conn != node_id && connections[direction.1].has_connection(conn) {

                node_id = conn;
                steps += 1;
                if steps == total_steps {
                    return node_id;
                }

                // find the diagonal orthogonal pair that points to the next in the walk
                direction = 'dir: {
                    let mut a = NodeId::NONE;
                    for conn in connections[node_id].conn_iter() {
                        if conn != direction.0 && conn != direction.1 {
                            if a == NodeId::NONE {
                                a = conn;
                            }
                            else {
                                break 'dir (a, conn);
                            }
                        }
                    }
                    panic!("didn't find pair")
                };

                break;
            }
        }
    }
}

// walks to edge and returns the node it landed on and the steps it took to get there
fn walk_to_edge(connections: &[Node; MAX_NODE_ID], from: NodeId) -> (NodeId, usize) {
    if connections[from].is_edge() || connections[from].is_corner() {
        return (from, 0);
    }

    // we will be moving through two columns to guaruntee moving in a straight line
    let (mut id_11, mut id_21, mut id_12, mut id_22) = {
        let first_id = from;
        let first = &connections[first_id];
        let second_id = first.conns[0];

        (first_id, second_id, first_id, second_id)
    };

    let mut steps = 0;

    // loop until edge is found
    loop {
        for conn_1 in connections[id_12].conn_iter() {
            for conn_2 in connections[id_22].conn_iter() {
                let potential_edge = &connections[conn_1];
                if conn_1 != id_11 && conn_2 != id_21 && conn_1 != id_22 && conn_2 != id_12 && potential_edge.has_connection(conn_2) {
                    steps += 1;

                    if potential_edge.is_edge() || potential_edge.is_corner() {
                        return (conn_1, steps);
                    }

                    (id_11, id_21, id_12, id_22) = (id_12, id_22, conn_1, conn_2);

                    break;
                }
            }
        }
    }
}

fn walk_edge_to_corner(connections: &[Node; MAX_NODE_ID], from: NodeId, mut direction: NodeId) -> (usize, NodeId, NodeId) {
    let (mut prev, mut curr) = (from, direction);
    if connections[curr].is_corner() {
        return (1, curr, prev);
    }

    let mut steps = 1;

    // loop over edges until corner is found
    loop {
        for conn in connections[curr].conn_iter() {

            let node = &connections[conn];
            if conn != prev {
                if node.is_corner() {
                    steps += 1;
                    return (steps, conn, curr);
                }
                else if node.is_edge() {
                    steps += 1;
                    (prev, curr) = (curr, conn);
                    break;
                }
            }
        }
    }
}

// non-zero allows for space optimization with option due to alignment
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
struct NodeId(Option<NonZeroUsize>);

impl NodeId {
    const NONE: Self = Self(None);

    fn is_none(&self) -> bool {
        self.0.is_none()
    }
}

impl From<usize> for NodeId {
    fn from(value: usize) -> Self {
        Self(Some(NonZeroUsize::new(value).unwrap()))
    }
}

impl FromStr for NodeId {
    type Err = <NonZeroUsize as FromStr>::Err;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(Some(s.parse::<NonZeroUsize>()?)))
    }
}

impl Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self.0 {
            Some(s) => s.get(),
            None => 0,
        })
    }
}

impl Index<NodeId> for [Node] {
    type Output = Node;

    fn index(&self, index: NodeId) -> &Self::Output {
        match index.0 {
            Some(index) => &self[index.get()],
            None => panic!(),
        }
    }
}

// literally the same as above, but "&mut" in a couple spots
impl IndexMut<NodeId> for [Node] {
    fn index_mut(&mut self, index: NodeId) -> &mut Self::Output {
        match index.0 {
            Some(index) => &mut self[index.get()],
            None => panic!(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Node {
    num_conns: usize,
    conns: [NodeId; 4],
}

impl Node {
    fn add_connection(&mut self, conn: NodeId) {
        for candidate in &mut self.conns {
            // already connected
            if *candidate == conn {
                break;
            }
            // found spot for new connection
            if candidate.is_none() {
                *candidate = conn;
                self.num_conns += 1;
                break;
            }
        }
    }

    fn has_connection(&self, conn: NodeId) -> bool {
        let conn = conn.into();
        self.conns.iter().any(|&candidate| candidate == conn)
    }

    fn is_edge(&self) -> bool {
        self.num_conns == 3
    }

    fn is_corner(&self) -> bool {
        self.num_conns == 2
    }

    fn conn_iter(&self) -> NodeIter<'_> {
        NodeIter {
            inner: self,
            index: 0,
        }
    }
}

struct NodeIter<'a> {
    inner: &'a Node,
    index: usize,
}

impl<'a> Iterator for NodeIter<'a> {
    type Item = NodeId;

    fn next(&mut self) -> Option<Self::Item> {
        let result = match self.inner.conns.get(self.index).copied()? {
            NodeId::NONE => None,
            id => Some(id),
        };
        self.index += 1;
        result
    }
}

#[derive(Debug, Clone, Copy)]
enum Orientation {
    NoOp,
    Rot90,
    Rot180,
    Rot270,
    Mir,
    Rot90Mir,
    Rot180Mir,
    Rot270Mir,
}

impl Orientation {
    const ALL: [Orientation; 8] = [
        Self::NoOp,
        Self::Rot90,
        Self::Rot180,
        Self::Rot270,
        Self::Mir,
        Self::Rot90Mir,
        Self::Rot180Mir,
        Self::Rot270Mir,
    ];

    fn apply(&self, pos: (isize, isize), width: usize) -> (isize, isize) {
        let (x, y) = pos;
        let width = width.cast_signed();

        let i = |v: isize| -> isize {
            width - v + 1
        };

        match self {
            Self::NoOp      => (  x,    y),
            Self::Rot90     => (i(y),   x),
            Self::Rot180    => (i(x), i(y)),
            Self::Rot270    => (  y,  i(x)),
            Self::Mir       => (i(x),   y),
            Self::Rot90Mir  => (  y,    x),
            Self::Rot180Mir => (  x,  i(y)),
            Self::Rot270Mir => (i(y), i(x)),
        }
    }
}
