use std::cmp::max;
use std::collections::{HashMap, HashSet, VecDeque};
use aoc2026::sample_utils::StringConsumer;
use aoc2026::utils;

#[derive(PartialEq)]
#[derive(Debug)]
pub struct I64tuple(pub i64, pub i64);

impl std::fmt::Display for I64tuple {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "({},{})", self.0, self.1)
  }
}

pub fn get_details<'a>() -> utils::ExecDetails<'a, i64, I64tuple> {
  return utils::ExecDetails {
    day: 6,
    samples: &[
      utils::Sample { data: include_bytes!("sample"), task1_expected: Some(6), task2_expected: None },
    ],
    input: include_bytes!("input"),
    task1_function: utils::Task::Ref(task1),
    task2_function: utils::Task::Ref(task2),
    task1_input_expected: 1249,
    task2_input_expected: I64tuple(12,22),
  };
}

#[allow(unused)]
fn main() {
  utils::exec(&get_details());
}

fn bfs_beyond_limit(
  graph: &HashMap<usize, Vec<u16>>,
  search_space: &mut HashSet<u16>,
  start: u16,
  limit: usize,
) -> bool {
  let mut visited = HashSet::new();
  let mut queue = VecDeque::new();
  let mut none_found = true;

  // 1. Initialize with (node, current_path_length)
  visited.insert(start);
  queue.push_back((start, 0));

  // 2. Process nodes level by level
  while let Some((current, depth)) = queue.pop_front() {
    // Process only once the path length exceeds the limit
    if depth > limit {
      none_found = false;
      search_space.remove(&current);
    }

    // 3. Safely look up neighbors (a node might be a sink with no outgoing edges)
    if let Some(neighbors) = graph.get(&(current as usize)) {
      for &neighbor in neighbors {
        if visited.insert(neighbor) {
          queue.push_back((neighbor, depth + 1));
        }
      }
    }
  }

  none_found
}

fn parse_graph(input: &[u8]) -> HashMap<usize, Vec<u16>> {
  let mut edges: HashMap<usize, Vec<u16>> = HashMap::with_capacity(2026);
  let mut consumer = StringConsumer::from_bytes(input);

  // Parse edges
  while let source_id = consumer.next_u16() && source_id != 0 {
    consumer.skip(1);

    while let dest_id = consumer.next_u16() && dest_id != 0 {
      edges.entry(source_id as usize).or_insert_with(Vec::new).push(dest_id as u16);
      edges.entry(dest_id as usize).or_insert_with(Vec::new).push(source_id);

      if consumer.is_end() || consumer.next() == '\n' {
        break;
      }
    }
  }

  edges
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
  let edges = parse_graph(input);

  let num_ids = edges.len();
  let grid_size = num_ids.isqrt();
  let max_path_len = num_ids / 2;

  // The greatest length from the center to any other path is the grid_size / 2 rounded down,
  // can I use that to remove candidates?

  let mut search_space: HashSet<u16> = edges.keys().filter_map(|&k| u16::try_from(k).ok()).collect::<HashSet<_>>();

  // TODO - Use binary search or previous maximum of search as a starting point
  let mut max_path_len = max(max_path_len / 16, 2);

  loop {
    let mut possible_midpoints: HashSet<u16> = HashSet::new();

    println!("Searching max path len of {}", max_path_len);

    //Iterate set popping elements
    while let Some(item) = search_space.iter().next().cloned() {
      let owned = search_space.take(&item); // Removes and returns Option<T>

      let possible = bfs_beyond_limit(
        &edges, &mut search_space, owned.unwrap(), max_path_len
      );

      if possible {
        possible_midpoints.insert(item as u16);
      }
    }

    if possible_midpoints.len() > 1 {
      println!("Found {} possible midpoints", possible_midpoints.len());
      search_space.clear();
      search_space.extend(possible_midpoints.drain());
      max_path_len = max_path_len - 1
    }
    else if possible_midpoints.is_empty() {
      panic!("Failed to find possible midpoints");
    }
    else {
      return possible_midpoints.iter().next().cloned().unwrap() as i64
    }
  }
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> I64tuple {
  let mut id_to_coords = HashMap::with_capacity(2000);

  // Hard-coded from the problem
  id_to_coords.insert(1, (47,30));
  id_to_coords.insert(2, (29,59));
  id_to_coords.insert(3, (56,35));

  let edges = parse_graph(input);

  let num_ids = edges.len();
  let grid_size = num_ids.isqrt();
  let max_path_len = num_ids / 2;



  // Build path from point 1 to point 2
  //

  I64tuple(0, 0)
}