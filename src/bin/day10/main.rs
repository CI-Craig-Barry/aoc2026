use std::collections::HashMap;
use std::mem::swap;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a, i64, i64> {
    return utils::ExecDetails {
        day: 10,
        samples: &[utils::Sample {
            data: include_bytes!("sample"),
            task1_expected: Some(48_384),
            task2_expected: Some(11_424),
        }],
        input: include_bytes!("input"),
        task1_function: utils::Task::Ref(task1),
        task2_function: utils::Task::Ref(task2),
        task1_input_expected: 39_055_785_984,
        task2_input_expected: 821_887_500,
    };
}

#[allow(unused)]
fn main() {
    utils::exec(&get_details());
}

enum Tile {
    Path,
    Crystal,
}
struct Region {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
    robot_starts: Vec<usize>,
    shelter_positions: Vec<usize>,
}

impl Region {
    fn get_neighbours(&self, pos: usize) -> Vec<usize> {
        let left = pos - 1;
        let right = pos + 1;
        let up = pos - self.width;
        let down = pos + self.width;
        let mut neighbours = Vec::new();

        for i in [down, right, left, up] {
            if matches!(self.tiles[i], Tile::Path) {
                neighbours.push(i);
            }
        }

        neighbours
    }

    fn print_debug(
        &self,
        robot_group: &RobotGroup
    ) {
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = x + (y * self.width);

                if robot_group.robot_positions.contains(&idx) {
                    print!("@");
                    continue;
                }
                else if self.shelter_positions.contains(&idx) {
                    print!("S");
                    continue;
                }

                let b = &self.tiles[idx];
                match b {
                    Tile::Path => print!("."),
                    Tile::Crystal => print!("#"),
                }
            }

            println!()
        }

        println!()
    }
}

fn parse_region(input: &[u8], offset: usize) -> (Region, usize) {
    let mut width = 0;
    let mut height = 0;
    let mut robot_starts = Vec::new();
    let mut shelter_positions = Vec::new();
    let mut tiles = Vec::with_capacity(1024);
    let mut line_len = 0;

    for &b in input[offset..].iter() {
        match b {
            b'\n' => {
                if width == 0 {
                    width = line_len;
                }

                if line_len == 0 {
                    return (
                        Region {
                            width,
                            height,
                            tiles,
                            robot_starts,
                            shelter_positions,
                        },
                        offset + (width + 1) * (height) + 1,
                    );
                }

                height += 1;
                line_len = 0;
                continue;
            }
            b'#' => {
                tiles.push(Tile::Crystal);
            }
            b'.' => {
                tiles.push(Tile::Path);
            }
            b'S' => {
                shelter_positions.push(tiles.len());
                tiles.push(Tile::Path);
            }
            b'@' => {
                robot_starts.push(tiles.len());
                tiles.push(Tile::Path);
            }
            _ => panic!("Bad input"),
        }
        line_len += 1;
    }

    height += 1;
    (
        Region {
            width,
            height,
            tiles,
            robot_starts,
            shelter_positions,
        },
        input.len(),
    )
}

fn parse_regions(input: &[u8]) -> Vec<Region> {
    let mut offset = 0;
    let input_len = input.len();
    let mut regions = Vec::with_capacity(5);

    while offset < input_len {
        let (region, o) = parse_region(input, offset);
        offset = o;
        regions.push(region)
    }

    regions
}

fn a_star_len(
    region: &Region,
    robot_group: &RobotGroup,
    distances: &Vec<usize>,
) -> Option<i32> {
    // let visited: HashMap<Vec<usize>, bool> = HashMap::new();
    let start = region.robot_starts.clone();
    let goal = region.shelter_positions.clone();

    let heuristic = |positions: &Vec<usize>| {
        let mut max_dist = 0;

        for robot_pos in positions {
            max_dist = max_dist.max(distances[*robot_pos]);
        }

        max_dist
    };

    let mut g_scores: HashMap<Vec<usize>, usize> = HashMap::new();
    g_scores.insert(start.clone(), 0);

    let mut f = heuristic(&start);
    let mut current = vec![(0usize, start)];
    let mut next = vec![];

    while !current.is_empty() {
        while !current.is_empty() {
            let (g, node) = current.pop().unwrap();
            let actual_g = g_scores.entry(node.clone()).or_insert(usize::MAX);

            // We found a shorter path here, not worth exploring
            if g > *actual_g {
                continue
            }

            // End goal found, return path length
            if node == goal {
                return Some(g as i32);
            }

            let neighbours = robot_group.get_all_dir_neighbours(region, &node);
            for neighbour in &neighbours {
                let tentative_g = g + 1;
                let neighbour_g = g_scores.entry(neighbour.clone()).or_insert(usize::MAX);

                if tentative_g < *neighbour_g {
                    g_scores.insert(neighbour.clone(), tentative_g);
                    let next_f = tentative_g + heuristic(&neighbour);

                    if next_f == f {
                        current.push((tentative_g, neighbour.clone()));
                    }
                    else {
                        next.push((tentative_g, neighbour.clone()))
                    }
                }
            }
        }

        swap(&mut current, &mut next);
        f = f + 1;
    }

    None
}

fn calc_num_moves_recur(
    region: &Region,
    pos: usize,
    visited: &mut Vec<bool>,
    target: usize,
    path_len: usize,
) -> usize {
    visited[pos] = true;

    for neighbour in region.get_neighbours(pos) {
        if !visited[neighbour] {
            let num_moves = calc_num_moves_recur(region, neighbour, visited, target, path_len + 1);
            if num_moves != usize::MAX {
                return num_moves;
            }
        }
    }

    if pos == target {
        return path_len;
    }

    usize::MAX
}

fn calc_num_moves(region: &Region, start: usize, end: usize) -> usize {
    let mut visited = vec![false; region.width * region.height];
    calc_num_moves_recur(region, start, &mut visited, end, 0)
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
    let regions = parse_regions(input);
    let mut result = 1;

    for region in &regions {
        assert_eq!(region.robot_starts.len(), region.shelter_positions.len());
        let mut moves_in_region = 0;

        for i in 0..region.robot_starts.len() {
            let robot_pos = region.robot_starts[i];
            let shelter_pos = region.shelter_positions[i];

            let num_moves = calc_num_moves(region, robot_pos, shelter_pos);
            moves_in_region += num_moves;
        }

        result *= moves_in_region;
    }

    result as i64
}

fn calc_dist_to_each_path_recur(
    region: &Region,
    pos: usize,
    visited: &mut Vec<bool>,
    distances: &mut Vec<usize>,
    path_len: usize,
) {
    visited[pos] = true;
    distances[pos] = path_len;

    for neighbour in region.get_neighbours(pos) {
        if !visited[neighbour] {
            calc_dist_to_each_path_recur(region, neighbour, visited, distances, path_len + 1);
        }
    }
}

fn calc_dist_to_each_path(region: &Region) -> Vec<usize> {
    let mut distances = vec![usize::MAX; region.width * region.height];
    let mut visited = vec![false; region.width * region.height];

    for shelter in &region.shelter_positions {
        calc_dist_to_each_path_recur(region, *shelter, &mut visited, &mut distances, 0);
    }
    distances
}

enum Direction {
    LEFT,
    RIGHT,
    DOWN,
    UP,
}

struct RobotGroup {
    robot_positions: Vec<usize>,
}

impl RobotGroup {
    fn get_move_idx(&self, region: &Region, pos: usize, direction: &Direction) -> usize {
        let mut next_pos = match direction {
            Direction::LEFT => pos - 1,
            Direction::RIGHT => pos + 1,
            Direction::UP => pos - region.width,
            Direction::DOWN => pos + region.width,
        };

        if matches!(region.tiles[next_pos], Tile::Crystal) {
            next_pos = pos;
        }

        next_pos
    }

    fn get_all_dir_neighbours(&self, region: &Region, current: &Vec<usize>) -> [Vec<usize>; 4] {
        let mut neighbours = [const { Vec::new() }; 4];

        let mut dir_idx = 0;
        for dir in [Direction::LEFT, Direction::RIGHT, Direction::UP, Direction::DOWN] {
            for robot_pos in current {
                let new_pos = self.get_move_idx(region, *robot_pos, &dir);
                neighbours[dir_idx].push(new_pos);
            }
            dir_idx += 1;
        }

        neighbours
    }

    // fn move_all(&mut self, region: &Region, direction: &Direction) {
    //     for i in 0..self.robot_positions.len() {
    //         let pos = self.robot_positions[i];
    //         let next_pos = self.get_move_idx(region, pos, direction);
    //         self.robot_positions[i] = next_pos;
    //     }
    // }
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
    let regions = parse_regions(input);
    let mut result = 1;

    for region in &regions {
        assert_eq!(region.robot_starts.len(), region.shelter_positions.len());
        let mut moves_in_region = 0;
        let mut robot_group = RobotGroup {
            robot_positions: region.robot_starts.clone(),
        };
        let distances = calc_dist_to_each_path(region);

        moves_in_region = a_star_len(
            region,
            &robot_group,
            &distances
        ).unwrap();

        result *= moves_in_region;
    }

    result as i64
}
