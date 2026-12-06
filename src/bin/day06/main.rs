use std::cmp::max;
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Div;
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
  let mut max_path_len = max(max_path_len / 20, 2);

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
      println!("Found midpoint at id {:?} and position ({}, {})", possible_midpoints, grid_size.div_ceil(2), grid_size.div_ceil(2));
      return possible_midpoints.iter().next().cloned().unwrap() as i64
    }
  }
}

fn bfs_to_target(
  graph: &HashMap<usize, Vec<u16>>,
  start: u16,
  target: u16,
) -> usize {
  let mut visited = HashSet::new();
  let mut queue = VecDeque::new();

  // 1. Initialize with (node, current_path_length)
  visited.insert(start);
  queue.push_back((start, 0));

  // 2. Process nodes level by level
  while let Some((current, depth)) = queue.pop_front() {
    if(current == target) {
      return depth;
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

  return usize::max_value();
}

fn manhattan_disk(x: i32, y: i32, n: i32) -> impl Iterator<Item = (i32, i32)> {
  (-n..=n).flat_map(move |dx| {
    let max_dy = n - dx.abs();
    (-max_dy..=max_dy).map(move |dy| (x + dx, y + dy))
  })
}


fn find_possible_coords(
  edges: &HashMap<usize, Vec<u16>>,
  id_to_coords: &HashMap<usize, (i32,i32)>,
  target_id: u16,
) -> Vec<(i32, i32)>
{
  let mut id_to_target_dist = HashMap::with_capacity(2000);

  let mut closest_id = None;
  let mut closest_dist = None;

  for (id, coord) in id_to_coords.iter() {
    let dist = bfs_to_target(&edges, *id as u16, target_id);
    id_to_target_dist.insert(id, dist);

    if(closest_id == None || dist < closest_dist.unwrap()) {
      closest_id = Some(id);
      closest_dist = Some(dist);
    }
  }

  let mut possible_coords = vec![];
  let closest_coord = id_to_coords.get(closest_id.unwrap()).unwrap();

  for (x,y) in manhattan_disk(closest_coord.0, closest_coord.1, closest_dist.unwrap() as i32) {
    let is_possible = id_to_target_dist.iter().all(|(id, &dist)| {
      let coord = id_to_coords[id];
      let manhattan_dist = (x - coord.0).abs() + (y - coord.1).abs();
      manhattan_dist <= dist as i32
    });

    if(is_possible)
    {
      possible_coords.push((x, y));
    }
  }

  possible_coords
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> I64tuple {
  let mut id_to_coords = HashMap::with_capacity(2000);

  // Hard-coded from the sample
  // id_to_coords.insert(1, (11,20));
  // id_to_coords.insert(2, (29,59));
  // id_to_coords.insert(3, (56,35));
  // let target_id = 7;

  // Hard-coded from the problem
  id_to_coords.insert(1, (47,30));
  id_to_coords.insert(2, (29,59));
  id_to_coords.insert(3, (56,35));
  let target_id = 2026;

  let edges = parse_graph(input);

  // let num_ids = edges.len();
  // let grid_size = num_ids.isqrt();
  // let max_path_len = num_ids / 2;

  // let path_len_1 = bfs_to_target(&edges, 1, target_id);
  // let path_len_2 = bfs_to_target(&edges, 2, target_id);
  // let path_len_3 = bfs_to_target(&edges, 3, target_id);
  // let path_len_4 = bfs_to_target(&edges, 1249, target_id);
  //
  // println!("Path length 1 is {}", path_len_1);
  // println!("Path length 2 is {}", path_len_2);
  // println!("Path length 3 is {}", path_len_3);
  // println!("Path length 1249 is {}", path_len_4);
  //
  //
  // let mut closest_id = None;
  // let mut closest_dist = None;
  //
  // for (id, coord) in id_to_coords.iter() {
  //   let dist = bfs_to_target(&edges, *id, target_id);
  //   id_to_target_dist.insert(id, dist);
  //
  //   if(closest_id == None || dist < closest_dist.unwrap()) {
  //     closest_id = Some(id);
  //     closest_dist = Some(dist);
  //   }
  // }
  //
  // let mut possible_coords = vec![];
  // let closest_coord = id_to_coords.get(closest_id.unwrap()).unwrap();
  //
  // // Iterate the diamond shape around the point the target is closest to
  // for dx in -(closest_dist.unwrap() as i32)..closest_dist.unwrap() as i32 + 1 {
  //   let rem = closest_dist.unwrap() as i32 - dx.abs();
  //   for dy in -(closest_dist.unwrap() as i32)..closest_dist.unwrap() as i32 {
  //     let x = closest_coord.0 + dx;
  //     let y = closest_coord.1 + dy;
  //
  //     let mut is_possible = true;
  //
  //     for (id, dist) in &id_to_target_dist {
  //       let coord = id_to_coords.get(id).unwrap();
  //       let manhattan_dist = ((x - coord.0).abs() + (y - coord.1).abs()) as i32;
  //
  //       if (*dist as i32) < manhattan_dist
  //       {
  //         is_possible = false;
  //         break;
  //       }
  //     }
  //
  //     if(is_possible)
  //     {
  //       possible_coords.push((x, y));
  //     }
  //   }
  // }

  let mut lowest = usize::max_value();

  for i in 4..2027 {
    let possible_target_coords = find_possible_coords(&edges, &id_to_coords, target_id);

    lowest = std::cmp::min(lowest, possible_target_coords.len());

    if(possible_target_coords.len() == 1)
    {
      let coord = possible_target_coords.get(0).unwrap();
      println!("Found coordinate {} at coord {:?}", i, coord);
      id_to_coords.insert(i, *coord);

      let possible_target_coords = find_possible_coords(&edges, &id_to_coords, target_id);
      if(possible_target_coords.len() == 1)
      {
        let coord = possible_target_coords.get(0).unwrap();
        return I64tuple(coord.0 as i64, coord.1 as i64);
        println!("Found {} possible midpoints", possible_target_coords.len());
      }
    }
  }

  println!("Found lowest possible {}", lowest);

  let possible_target_coords_1 = find_possible_coords(&edges, &id_to_coords, target_id);
  println!("Possible initial target coords: {:?}", possible_target_coords_1);

  let possible_center_coords = find_possible_coords(&edges, &id_to_coords, 1249);
  println!("Possible center coords: {:?}", possible_center_coords);
  //
  // for center in possible_center_coords {
  //   id_to_coords.insert(1249, center);
  //   let possible_target_coords = find_possible_coords(&edges, &id_to_coords, target_id);
  //
  //   if(possible_target_coords.len() >= 1)
  //   {
  //     println!("Found target coords: {:?} with center {},{}", possible_target_coords, center.0, center.1);
  //   }
  // }




  // TODO: Given the task 1 solution I can find the mid-point of the graph
  //       who's coordinates are known as well

  I64tuple(-1, -1)
}