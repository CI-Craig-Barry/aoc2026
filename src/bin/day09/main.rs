use aoc2026::utils;
use colored::Colorize;
use rand::{RngExt, SeedableRng};
use rand::rngs::StdRng;

pub fn get_details<'a>() -> utils::ExecDetails<'a, u64, u64> {
    return utils::ExecDetails {
        day: 9,
        samples: &[
            utils::Sample {
                data: include_bytes!("tiny_sample"),
                task1_expected: Some(50_104),
                task2_expected: Some(50_104),
            },
            utils::Sample {
                data: include_bytes!("medium_sample"),
                task1_expected: Some(290_521),
                task2_expected: Some(662_985),
            },
            utils::Sample {
                data: include_bytes!("large_sample"),
                task1_expected: Some(1_853_455),
                task2_expected: Some(2_663_193),
            },
        ],
        input: include_bytes!("input"),
        task1_function: utils::Task::Mut(task1),
        task2_function: utils::Task::Ref(task2),
        task1_input_expected: 7_959_231_091,
        task2_input_expected: 8_720_442_845,
    };
}

#[allow(unused)]
fn main() {
    utils::exec(&get_details());
}

const MICROSECONDS_LOOKUP: [u8; 128] = {
    let mut lookup = [0; 128];
    lookup[b'|' as usize] = 2;
    lookup[b'-' as usize] = 3;
    lookup[b'F' as usize] = 5;
    lookup[b'7' as usize] = 7;
    lookup[b'L' as usize] = 11;
    lookup[b'J' as usize] = 13;
    lookup
};

const LEFT_POSSIBLE_LOOKUP: [bool; 128] = {
    let mut lookup = [false; 128];
    lookup[b'.' as usize] = true;
    lookup[b'-' as usize] = true;
    lookup[b'F' as usize] = true;
    lookup[b'L' as usize] = true;
    lookup
};

const RIGHT_POSSIBLE_LOOKUP: [bool; 128] = {
    let mut lookup = [false; 128];
    lookup[b'.' as usize] = true;
    lookup[b'-' as usize] = true;
    lookup[b'J' as usize] = true;
    lookup[b'7' as usize] = true;
    lookup
};

const UP_POSSIBLE_LOOKUP: [bool; 128] = {
    let mut lookup = [false; 128];
    lookup[b'.' as usize] = true;
    lookup[b'|' as usize] = true;
    lookup[b'F' as usize] = true;
    lookup[b'7' as usize] = true;
    lookup
};

const DOWN_POSSIBLE_LOOKUP: [bool; 128] = {
    let mut lookup = [false; 128];
    lookup[b'.' as usize] = true;
    lookup[b'|' as usize] = true;
    lookup[b'L' as usize] = true;
    lookup[b'J' as usize] = true;
    lookup
};

// Lookup of lookup[right][left][up][down] => character
const CHAR_LOOKUP: [[[[u8; 2]; 2]; 2]; 2] = {
    let mut lookup = [[[[b'.'; 2]; 2]; 2]; 2];

    lookup[1][1][0][0] = b'-';
    lookup[1][0][0][0] = b'-';
    lookup[0][1][0][0] = b'-';

    lookup[0][0][0][1] = b'|';
    lookup[0][0][1][0] = b'|';
    lookup[0][0][1][1] = b'|';

    lookup[1][0][0][1] = b'7';
    lookup[0][1][0][1] = b'F';
    lookup[0][1][1][0] = b'L';
    lookup[1][0][1][0] = b'J';

    lookup
};

type Int = u64;

fn idx_to_coord(idx: usize, stride: usize) -> (Int, Int) {
    (idx as Int % stride as Int, idx as Int / stride as Int)
}

fn fill_in_required(input: &mut [u8], size: usize) {
    let stride = size + 1;
    let edge_overflow = size - 1;

    loop {
        let mut any_changes = false;
        let mut idx = 0;

        for y in 0..size {
            for x in 0..size {
                let cur_char = input[idx as usize];
                if cur_char != b'.' {
                    idx += 1;
                    continue;
                }

                let left_possible = x > 0 && LEFT_POSSIBLE_LOOKUP[input[idx - 1] as usize];
                let right_possible =
                    x < edge_overflow && RIGHT_POSSIBLE_LOOKUP[input[idx + 1] as usize];
                let up_possible = y > 0 && UP_POSSIBLE_LOOKUP[input[idx - stride] as usize];
                let down_possible =
                    y < edge_overflow && DOWN_POSSIBLE_LOOKUP[input[idx + stride] as usize];

                let left_required = left_possible && input[idx - 1] != b'.';
                let right_required = right_possible && input[idx + 1] != b'.';
                let up_required = up_possible && input[idx - stride] != b'.';
                let down_required = down_possible && input[idx + stride] != b'.';

                let num_required = left_required as Int
                    + right_required as Int
                    + up_required as Int
                    + down_required as Int;
                let num_possible = left_possible as Int
                    + right_possible as Int
                    + up_possible as Int
                    + down_possible as Int;

                let new_char;
                assert!(
                    num_required <= 2,
                    "Can't have more than 2 required directions"
                );

                if num_required == 2 {
                    new_char = CHAR_LOOKUP[left_required as usize][right_required as usize]
                        [up_required as usize][down_required as usize];
                }
                // More than 2 possible here would mean its not definitive what it should be
                else if num_required == 1 && num_possible == 2 {
                    new_char = CHAR_LOOKUP[(left_required || left_possible) as usize]
                        [(right_required || right_possible) as usize]
                        [(up_required || up_possible) as usize]
                        [(down_required || down_possible) as usize];
                } else {
                    new_char = CHAR_LOOKUP[left_possible as usize][right_possible as usize]
                        [up_possible as usize][down_possible as usize];
                }

                if new_char != cur_char {
                    any_changes = true;
                    input[idx] = new_char;
                }
                idx += 1;
            }

            idx += 1; // Skip newline
        }

        if !any_changes {
            // println!("==Finish==\n{}", std::str::from_utf8(input).unwrap());
            return;
        }
    }
}

fn calc_microseconds(input: &[u8], size: usize) -> Int {
    let mut microseconds = 0u64;
    let mut idx = 0;

    for y in 0..size {
        for x in 0..size {
            let base_print_time = MICROSECONDS_LOOKUP[input[idx] as usize] as Int;
            let print_time = base_print_time * (1 + (x as Int * 1000) + (y as Int));
            microseconds += print_time;
            idx += 1;
        }

        idx += 1; // Skip newline
    }

    microseconds
}

#[allow(unused_variables)]
pub fn task1(input: &mut [u8]) -> u64 {
    let size = input.len().isqrt();
    fill_in_required(input, size);
    calc_microseconds(input, size) as Int

    // let grid_size = input.len().isqrt() as usize;
    //
    // let mut grid = SubPathStructure::new(grid_size * grid_size, grid_size, true);
    // grid.initialize(input, grid_size);
    //
    // grid.print_debug();
    // grid.infer_actives_from_unknowns();
    // grid.print_debug();
    //
    // grid.calc_cost()
}

const RIGHT_DIR: usize = 0;
const LEFT_DIR: usize = 1;
const UP_DIR: usize = 2;
const DOWN_DIR: usize = 3;

const BANNED: u16 = 1;
const ACTIVE: u16 = 8;
const UNKNOWN: u16 = 64;

struct SubPathStructure {
    cell_to_path_map: Vec<Int>,
    path_sizes: Vec<usize>,
    path_heads: Vec<Int>,
    path_tails: Vec<Int>,
    edges: Vec<[u16; 4]>,
    grid_size: usize,
    num_unblocked_cells: usize,
    skip_ban_preature: bool
}

impl SubPathStructure {
    fn new(num_subpaths: usize, grid_size: usize, skip_ban_preature: bool) -> Self {
        Self {
            cell_to_path_map: (0..num_subpaths).map(|x| x as Int).collect(),
            path_sizes: vec![1; num_subpaths],
            path_heads: (0..num_subpaths).map(|x| x as Int).collect(),
            path_tails: (0..num_subpaths).map(|x| x as Int).collect(),
            edges: vec![[UNKNOWN; 4]; num_subpaths],
            grid_size,
            num_unblocked_cells: 0,
            skip_ban_preature
        }
    }

    fn initialize(&mut self, input: &[u8], grid_size: usize) {
        self.initialize_edges(input, grid_size);
        self.initialize_connections();

        // Calculate number of unblocked cells
        let num_cells = grid_size * grid_size;
        self.num_unblocked_cells = (0..num_cells)
            .filter(|&c| self.edges[c] != [BANNED; 4])
            .count();

        // If a cell is active in a path ban its other edges
        // (and propagate that to the corresponding cells)
        for cell in 0..num_cells {
            self.ban_non_active_edges(cell);
        }

        if !self.skip_ban_preature {
            for cell in 0..num_cells {
                self.ban_premature_cycle(cell);
            }
        }
    }

    fn initialize_edges(&mut self, input: &[u8], grid_size: usize) {
        let stride = grid_size + 1;
        let edge_overflow = grid_size as Int - 1;

        let mut idx = 0;
        for (input_idx, &b) in input.iter().enumerate() {
            match b {
                b'\n' => {
                    continue;
                }
                b'#' => {
                    self.edges[idx] = [BANNED; 4];
                    idx += 1;
                }
                b'F' => {
                    self.edges[idx] = [ACTIVE, BANNED, BANNED, ACTIVE];
                    idx += 1;
                }
                b'L' => {
                    self.edges[idx] = [ACTIVE, BANNED, ACTIVE, BANNED];
                    idx += 1;
                }
                b'J' => {
                    self.edges[idx] = [BANNED, ACTIVE, ACTIVE, BANNED];
                    idx += 1;
                }
                b'7' => {
                    self.edges[idx] = [BANNED, ACTIVE, BANNED, ACTIVE];
                    idx += 1;
                }
                b'-' => {
                    self.edges[idx] = [ACTIVE, ACTIVE, BANNED, BANNED];
                    idx += 1;
                }
                b'|' => {
                    self.edges[idx] = [BANNED, BANNED, ACTIVE, ACTIVE];
                    idx += 1;
                }
                b'.' => {
                    let (x, y) = idx_to_coord(idx, grid_size);
                    let right_possible = x < edge_overflow && RIGHT_POSSIBLE_LOOKUP[input[input_idx + 1] as usize];
                    let left_possible = x > 0 && LEFT_POSSIBLE_LOOKUP[input[input_idx - 1] as usize];
                    let up_possible = y > 0 && UP_POSSIBLE_LOOKUP[input[input_idx - stride] as usize];
                    let down_possible = y < edge_overflow && DOWN_POSSIBLE_LOOKUP[input[input_idx + stride] as usize];

                    let right_required = right_possible && input[input_idx + 1] != b'.';
                    let left_required = left_possible && input[input_idx - 1] != b'.';
                    let up_required = up_possible && input[input_idx - stride] != b'.';
                    let down_required = down_possible && input[input_idx + stride] != b'.';

                    self.edges[idx] = [
                        if right_required { ACTIVE } else if right_possible { UNKNOWN } else { BANNED },
                        if left_required  { ACTIVE } else if left_possible  { UNKNOWN } else { BANNED },
                        if up_required    { ACTIVE } else if up_possible    { UNKNOWN } else { BANNED },
                        if down_required  { ACTIVE } else if down_possible  { UNKNOWN } else { BANNED },
                    ];
                    idx += 1;
                }
                _ => unreachable!("Bad character in input: {}", b),
            }
        }
    }

    fn initialize_connections(&mut self)
    {
        let num_cells = self.grid_size * self.grid_size;
        for cell in 0..num_cells {
            for neighbour in self.active_neighbours(cell as Int) {
                self.combine_paths(cell as Int, neighbour);
            }
        }
    }

    fn infer_actives_from_unknowns(&mut self) {
        let mut done = false;
        let num_cells = self.grid_size * self.grid_size;

        while !done {
            done = true;

            for cell in 0..num_cells {
                let edges = self.edges[cell];
                let edge_total = (edges[RIGHT_DIR]) +
                    (edges[LEFT_DIR]) +
                    (edges[UP_DIR]) +
                    (edges[DOWN_DIR]);

                // If we have 2 unknowns & 2 banned or 1 unknown & 1 banned then we
                // we can infer exactly what this edge is supposed to be trivially
                if edge_total == (UNKNOWN * 2 + BANNED * 2) ||
                    edge_total == (UNKNOWN + ACTIVE + BANNED * 2) {
                    done = false;

                    for dir in [RIGHT_DIR, LEFT_DIR, UP_DIR, DOWN_DIR] {
                        if self.edges[cell][dir] == UNKNOWN {
                            self.activate(cell, dir);
                        }
                    }
                }
            }
        }
    }

    /// Utility that sets an edge for a given cell in a given direction sets
    /// the corresponding edge of the other cell
    fn set_both_edges(&mut self, cell: usize, dir: usize, state: u16) {
        let neighbour = self
            .move_dir(cell as Int, dir)
            .expect("Edge points off the grid") as usize;

        self.edges[cell][dir] = state;

        let rev = self.reverse_dir(dir);
        self.edges[neighbour][rev] = state;
    }

    /// A cell with 2 active edges is full: ban all remaining unknown edges (both sides)
    fn ban_non_active_edges(&mut self, cell: usize) {
        // Requires 2 active edges to ban other edges
        let edges = self.edges[cell];
        if edges.iter().filter(|&&e| e == ACTIVE).count() != 2 {
            return
        }

        // Has 2 active edges, ban any unknown edges
        for dir in [RIGHT_DIR, LEFT_DIR, UP_DIR, DOWN_DIR] {
            if edges[dir] == UNKNOWN {
                self.set_both_edges(cell, dir, BANNED);
            }
        }
    }

    /// If the end of two paths are adjacent, then we can ban the edge between
    /// them as that edge will create a cycle. We can then use this as a point
    /// to infer additional edges. This is the key to propagation into empty
    /// pockets where we have no information
    fn ban_premature_cycle(&mut self, cell: usize) {
        let root = self.find_parent(cell as Int) as usize;
        let path_size = self.path_sizes[root];

        // This check is required because once you are trying to close the cycle
        // of the entire path then we actually do want a cycle, so we ignore
        // it up until the point we can't anymore (path <= 1 is just a check
        // to skip paths where this can't possibly occur)
        if path_size >= self.num_unblocked_cells || path_size <= 1 {
            return;
        }

        // Check this is not a path
        let (head, tail) = (self.path_heads[root], self.path_tails[root]);

        for dir in [RIGHT_DIR, LEFT_DIR, UP_DIR, DOWN_DIR] {
            if self.edges[head as usize][dir] == UNKNOWN
                && self.move_dir(head, dir) == Some(tail)
            {
                self.set_both_edges(head as usize, dir, BANNED);
            }
        }
    }

    /// Mark an edge active, merge the paths and propagate bans to nearby cells
    fn activate(&mut self, cell: usize, dir: usize) {
        let neighbour = self
            .move_dir(cell as Int, dir)
            .unwrap() as usize;

        self.set_both_edges(cell, dir, ACTIVE);

        self.combine_paths(cell as Int, neighbour as Int);

        self.ban_non_active_edges(cell);
        self.ban_non_active_edges(neighbour);

        if !self.skip_ban_preature
        {
            self.ban_premature_cycle(cell);
        }
    }

    fn reverse_dir(&self, dir: usize) -> usize {
        match dir {
            DOWN_DIR => UP_DIR,
            UP_DIR => DOWN_DIR,
            LEFT_DIR => RIGHT_DIR,
            RIGHT_DIR => LEFT_DIR,
            _ => unreachable!("Bad direction: {}", dir)
        }
    }

    fn move_dir(&self, from: Int, dir: usize) -> Option<Int>{
        match dir {
            RIGHT_DIR => {
                if from as usize % self.grid_size == self.grid_size - 1 {
                    return None
                }
                Some (from + 1)
            },
            LEFT_DIR => {
                if from as usize % self.grid_size == 0 {
                    return None
                }
                Some(from - 1)
            },
            UP_DIR => {
                let idx = from as i64 - self.grid_size as i64;
                if idx < 0 {
                    return None
                }
                Some(idx as Int)
            },
            DOWN_DIR => {
                let idx = self.grid_size as Int + from;
                if idx >= (self.grid_size * self.grid_size) as u64 {
                    return None
                }
                Some(idx)
            },
            _ => unreachable!("Bad direction: {}", dir)
        }
    }

    fn find_parent(&mut self, x: Int) -> Int {
        let mut i = x as usize;

        while self.cell_to_path_map[i] as usize != i {
            let next = self.cell_to_path_map[i];
            self.cell_to_path_map[i] = self.cell_to_path_map[next as usize];
            i = next as usize;
        }

        i as Int
    }

    fn active_neighbours(&self, idx: Int) -> Vec<Int> {
        let mut neighbours = Vec::with_capacity(4);
        let edges = self.edges[idx as usize];

        if edges[RIGHT_DIR] == ACTIVE {
            neighbours.push(idx + 1);
        }
        if edges[LEFT_DIR] == ACTIVE {
            neighbours.push(idx - 1);
        }
        if edges[UP_DIR] == ACTIVE {
            neighbours.push(idx - self.grid_size as Int);
        }
        if edges[DOWN_DIR] == ACTIVE {
            neighbours.push(idx + self.grid_size as Int);
        }

        neighbours
    }

    fn combine_paths(&mut self, a: Int, b: Int) -> bool {
        let mut a_parent = self.find_parent(a);
        let mut b_parent = self.find_parent(b);

        // Already connected
        if a_parent == b_parent {
            return false;
        }

        let other_a = self.opposite_path_end(a_parent, a);
        let other_b = self.opposite_path_end(b_parent, b);

        if self.path_sizes[a_parent as usize] < self.path_sizes[b_parent as usize] {
            std::mem::swap(&mut a_parent, &mut b_parent);
        }

        self.cell_to_path_map[b_parent as usize] = a_parent;
        self.path_sizes[a_parent as usize] += self.path_sizes[b_parent as usize];
        self.path_heads[a_parent as usize] = other_a;
        self.path_tails[a_parent as usize] = other_b;

        true
    }

    fn opposite_path_end(&self, root: Int, end: Int) -> Int {
        let (head, tail) = (
            self.path_heads[root as usize],
            self.path_tails[root as usize],
        );
        debug_assert!(
            end == head || end == tail,
            "node {end} is not an open endpoint ({head}, {tail})"
        );
        if end == head { tail } else { head }
    }

    fn calc_cost(&self) -> u64 {
        let mut microseconds = 0u64;

        const COST_LOOKUP: [[[[u8; 2]; 2]; 2]; 2] = {
            let mut lookup = [[[[0; 2]; 2]; 2]; 2];
            lookup[0][0][1][1] = 2;
            lookup[1][1][0][0] = 3;
            lookup[1][0][0][1] = 5;
            lookup[0][1][0][1] = 7;
            lookup[1][0][1][0] = 11;
            lookup[0][1][1][0] = 13;
            lookup
        };


        for y in 0..self.grid_size {
            for x in 0..self.grid_size {
                let edges = self.edges[x + y * self.grid_size];
                let base_print_time = COST_LOOKUP[(edges[RIGHT_DIR] == ACTIVE) as usize]
                    [(edges[LEFT_DIR] == ACTIVE) as usize]
                    [(edges[UP_DIR] == ACTIVE) as usize]
                    [(edges[DOWN_DIR] == ACTIVE) as usize] as Int;
                let print_time = base_print_time * (1 + (x as Int * 1000) + (y as Int));
                microseconds += print_time;
            }
        }

        microseconds
    }

    #[allow(unused)]
    fn print_debug(&mut self) {
        // Right, left, down, up
        const PRINT_CHAR_LOOKUP: [[[[char; 2]; 2]; 2]; 2] = {
            let mut lookup = [[[[' '; 2]; 2]; 2]; 2];

            lookup[1][1][0][0] = '\u{2550}'; // Horizontal bar
            lookup[0][0][1][1] = '\u{2551}'; // Vertical bar
            lookup[1][0][1][0] = '\u{255A}'; // Bottom-left
            lookup[0][1][1][0] = '\u{255D}'; // Bottom-right
            lookup[0][1][0][1] = '\u{2557}'; // Top-right
            lookup[1][0][0][1] = '\u{2554}'; // Top-left

            lookup
        };

        let get_print_chr = |edge: [u16; 4]| -> char {
            let total = edge[0] + edge[1] + edge[2] + edge[3];
            // Actual blocked out square
            if total == BANNED * 4 {
                return '\u{25A0}';
            }

            PRINT_CHAR_LOOKUP[(edge[0] == ACTIVE) as usize]
                [(edge[1] == ACTIVE) as usize]
                [(edge[2] == ACTIVE) as usize]
                [(edge[3] == ACTIVE) as usize]
        };

        let mut rng = StdRng::seed_from_u64(42);
        let mut color_map: Vec<[u8; 3]> = vec![[255, 255, 255]; (self.grid_size * self.grid_size) as usize];
        for color in &mut color_map {
            *color = rng.random();
        }

        println!("=================================================================================");
        for y in 0..self.grid_size {
            for x in 0..self.grid_size {
                let idx = (y * self.grid_size + x) as Int;
                let parent = self.find_parent(idx);
                let edges = self.edges[idx as usize];
                let color = color_map[parent as usize];

                let chr = get_print_chr(edges);
                if chr == '\u{25A0}' {
                    print!("{}", format!("{chr}").truecolor(255, 0, 0));
                } else if chr != ' ' {
                    print!("{}", format!("{chr}").truecolor(color[0], color[1], color[2]));
                } else {
                    print!("{}", ".".truecolor(12, 12, 12));
                }
            }
            println!()
        }
    }
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> u64 {
    let grid_size = input.len().isqrt() as usize;

    let mut grid = SubPathStructure::new(grid_size * grid_size, grid_size, false);
    grid.initialize(input, grid_size);

    // grid.print_debug();
    grid.infer_actives_from_unknowns();
    // grid.print_debug();

    grid.calc_cost()
}
