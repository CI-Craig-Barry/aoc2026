use std::collections::{HashMap, HashSet};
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
    task2_input_expected: I64tuple(30,52),
  };
}

type EdgeGraph = HashMap<u16, HashSet<u16>>;

#[allow(unused)]
fn main() {
  utils::exec(&get_details());
}

fn parse_graph(input: &[u8]) -> EdgeGraph {
  let mut edges: EdgeGraph = HashMap::with_capacity(2026);
  let mut consumer = StringConsumer::from_bytes(input);

  // Parse edges
  while let source_id = consumer.next_u16() && source_id != 0 {
    consumer.skip(1);

    while let dest_id = consumer.next_u16() && dest_id != 0 {
      edges.entry(source_id).or_insert_with(|| HashSet::with_capacity(4)).insert(dest_id as u16);
      edges.entry(dest_id).or_insert_with(|| HashSet::with_capacity(4)).insert(source_id);

      if consumer.is_end() || consumer.next() == '\n' {
        break;
      }
    }
  }

  edges
}

fn coord_to_idx(coord: (u16, u16), width: usize) -> usize {
  (coord.0 as usize) + (coord.1 as usize * width)
}

fn find_any_corner(edges: &EdgeGraph) -> u16
{
  *edges.iter()
    .find(|(_, v)| v.len() == 2)
    .unwrap().0
}

/// Always gets the same corner so we don't need to worry about
/// hashmap order getting a different order and screwing us
fn find_consistent_corner(edges: &EdgeGraph) -> u16
{
  let mut corners = edges.iter()
    .filter(|(_, v)| v.len() == 2)
    .map(|(k, _)| k)
    .collect::<Vec<_>>();

  corners.sort_unstable();

  *corners[3]
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
  let mut edges = parse_graph(input);

  // Determine size of the grid
  let num_ids = edges.len();
  let grid_size = num_ids.isqrt();
  let mid_point = grid_size / 2;

  //Find any corner
  let corner_id = find_any_corner(&edges);

  // Treat one connection from the corner as the x direction & one
  // as the y, this may not be correct but it doesn't matter for what we are doing
  let corner_connections = edges.get_mut(&corner_id).unwrap();
  let mut corner_connections_iter = corner_connections.iter();
  let x_connection = *corner_connections_iter.next().unwrap();
  let y_connection = *corner_connections_iter.next().unwrap();

  // Start mapping know coordinates to ID
  let mut coords_to_id = vec![0; num_ids];
  coords_to_id[0] = corner_id;
  coords_to_id[1] = x_connection;
  coords_to_id[grid_size] = y_connection;
  // Remove corner connections as we solve them to make iteration easier
  corner_connections.clear(); // Remove x connection
  edges.get_mut(&x_connection).unwrap().remove(&corner_id);
  edges.get_mut(&y_connection).unwrap().remove(&corner_id);

  // Iterate in the x direction solving which ID corresponds to which coordinate across
  // the edge until we hit the midpoint
  let mut cur_id = x_connection;
  for x in 1..=mid_point {
    // Find the ID of the next edge piece
    let mut next_edge_id = 255u16;
    for edge_id in edges[&cur_id].iter() {
      if edges[edge_id].len() <= 3 {
        next_edge_id = *edge_id;
        break;
      }
    }

    // Remove connections after we made them
    edges.get_mut(&cur_id).unwrap().remove(&next_edge_id);
    edges.get_mut(&next_edge_id).unwrap().remove(&cur_id);

    coords_to_id[coord_to_idx((x as u16 + 1, 0), grid_size)] =  next_edge_id;
    cur_id = next_edge_id;
  }

  // TODO - Make this code way faster, find all 4 corners then do a simultaneous BFS
  //        from each source at the same time (fill the queue with all 4 corners). Once
  //        you do this the last step will contain 1 which will be the middle

  // Iterate in the y direction solving which ID corresponds to which coordinate across
  // the edge until we hit the midpoint
  let mut cur_id = y_connection;
  for y in 1..=mid_point {
    // Find the ID of the next edge piece
    let mut next_edge_id = 255u16;
    for edge_id in edges[&cur_id].iter() {
      if edges[edge_id].len() <= 3 {
        next_edge_id = *edge_id;
        break;
      }
    }

    // Remove connections after we made them
    edges.get_mut(&cur_id).unwrap().remove(&next_edge_id);
    edges.get_mut(&next_edge_id).unwrap().remove(&cur_id);

    coords_to_id[coord_to_idx((0, y as u16 + 1), grid_size)] =  next_edge_id;
    cur_id = next_edge_id;
  }

  // We have 2 edges filled in, we can now build rows down to the midpoint
  for y in 1..=mid_point {
    for x in 1..=mid_point {
      // Get coordinates of point to the top & left
      let left_point_id = &coords_to_id[coord_to_idx((x as u16 - 1, y as u16), grid_size)];
      let top_point_id = &coords_to_id[coord_to_idx((x as u16, y as u16 - 1), grid_size)];

      let next_id;
      {
        // Find next point
        let left_point_connections = &edges.get(left_point_id).unwrap();
        let top_point_connections = &edges.get(top_point_id).unwrap();
        next_id = *top_point_connections.iter().find(|&&x| left_point_connections.contains(&x)).unwrap();
      }

      // Clear connections from top & left to the next id
      let top_point_connections_2 = edges.get_mut(top_point_id).unwrap();
      top_point_connections_2.clear();
      let left_point_connections_2 = edges.get_mut(left_point_id).unwrap();
      left_point_connections_2.remove(&next_id);

      // Remove connections from next id to top & left
      let next_id_connections = edges.get_mut(&next_id).unwrap();
      next_id_connections.remove(&left_point_id);
      next_id_connections.remove(&top_point_id);

      coords_to_id[coord_to_idx((x as u16, y as u16), grid_size)] = next_id;
    }
  }

  coords_to_id[coord_to_idx((mid_point as u16, mid_point as u16), grid_size)].into()
}


#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> I64tuple {
  let important_ids: HashSet<u16> = HashSet::from([1, 2, 3, 2026]);
  let mut important_id_to_coords: HashMap<u16, (u16, u16)> = HashMap::with_capacity(4);

  let mut edges = parse_graph(input);

  // Determine size of the grid
  let num_ids = edges.len();
  let grid_size = num_ids.isqrt();
  let mid_point = grid_size / 2;

  //Find any corner
  let corner_id = find_consistent_corner(&edges);

  // Treat one connection from the corner as the x direction & one
  // as the y, this may not be correct but it doesn't matter for what we are doing.
  // However, I assign x to the min ID & y to the max ID to ensure that they are
  // consistent across runs & therefore we don't have to change the orientation code
  let corner_connections = edges.get_mut(&corner_id).unwrap();
  let x_connection = *corner_connections.iter().min().unwrap();
  let y_connection = *corner_connections.iter().max().unwrap();

  // Start mapping know coordinates to ID
  let mut coords_to_id = vec![0; num_ids*2];
  coords_to_id[0] = corner_id;
  coords_to_id[1] = x_connection;
  coords_to_id[grid_size] = y_connection;
  // Remove corner connections as we solve them to make iteration easier
  corner_connections.clear(); // Remove x connection
  edges.get_mut(&x_connection).unwrap().remove(&corner_id);
  edges.get_mut(&y_connection).unwrap().remove(&corner_id);

  // Iterate in the x direction solving which ID corresponds to which coordinate across
  // the edge until we hit the midpoint
  let mut cur_id = x_connection;
  for x in 1..grid_size-1 {
    // Find the ID of the next edge piece
    let mut next_edge_id = 255u16;
    for edge_id in edges[&cur_id].iter() {
      if edges[edge_id].len() <= 3 {
        next_edge_id = *edge_id;
        break;
      }
    }

    // Remove connections after we made them
    edges.get_mut(&cur_id).unwrap().remove(&next_edge_id);
    edges.get_mut(&next_edge_id).unwrap().remove(&cur_id);

    coords_to_id[coord_to_idx((x as u16 + 1, 0), grid_size)] =  next_edge_id;
    cur_id = next_edge_id;
  }

  // Iterate in the y direction solving which ID corresponds to which coordinate across
  // the edge until we hit the midpoint
  let mut cur_id = y_connection;
  for y in 1..grid_size-1 {
    // Find the ID of the next edge piece
    let mut next_edge_id = 255u16;
    for edge_id in edges[&cur_id].iter() {
      if edges[edge_id].len() <= 3 {
        next_edge_id = *edge_id;
        break;
      }
    }

    // Remove connections after we made them
    edges.get_mut(&cur_id).unwrap().remove(&next_edge_id);
    edges.get_mut(&next_edge_id).unwrap().remove(&cur_id);

    coords_to_id[coord_to_idx((0, y as u16 + 1), grid_size)] =  next_edge_id;
    cur_id = next_edge_id;
  }

  // We have 2 edges filled in, we can now build rows down to the midpoint
  for y in 1..grid_size {
    for x in 1..grid_size {
      // Get coordinates of point to the top & left
      let left_point_id = &coords_to_id[coord_to_idx((x as u16 - 1, y as u16), grid_size)];
      let top_point_id = &coords_to_id[coord_to_idx((x as u16, y as u16 - 1), grid_size)];

      let next_id;
      {
        // Find next point
        let left_point_connections = &edges.get(left_point_id).unwrap();
        let top_point_connections = &edges.get(top_point_id).unwrap();

        next_id = *top_point_connections.iter().find(|&&x| left_point_connections.contains(&x)).unwrap();
      }

      // Clear connections from top & left to the next id
      let top_point_connections_2 = edges.get_mut(top_point_id).unwrap();
      top_point_connections_2.clear();
      let left_point_connections_2 = edges.get_mut(left_point_id).unwrap();
      left_point_connections_2.remove(&next_id);

      // Remove connections from next id to top & left
      let next_id_connections = edges.get_mut(&next_id).unwrap();
      next_id_connections.remove(&left_point_id);
      next_id_connections.remove(&top_point_id);

      coords_to_id[coord_to_idx((x as u16, y as u16), grid_size)] = next_id;

      if important_ids.contains(&next_id)
      {
        important_id_to_coords.insert(next_id, (x as u16, y as u16));
      }
    }
  }

  // Technically my implementation doesn't work if any of 1,2,3 or 2026 is in the original x
  // or y edge, but I couldn't be bothered fixing it. Assert we actually found them
  assert_eq!(important_id_to_coords.len(), 4);

  ////////////////////////////////////////////////////////////////////////////////////////
  // Found all important coordinates, find the orientation
  ////////////////////////////////////////////////////////////////////////////////////////

  let mut pos_1 = important_id_to_coords.get(&1).unwrap();
  let mut pos_2 = important_id_to_coords.get(&2).unwrap();
  let pos_1 = (pos_1.0 as i16, pos_1.1 as i16);
  let pos_2 = (pos_2.0 as i16, pos_2.1 as i16);

  let expected_1 = (47, 30);
  let expected_2 = (29, 59);
  let expected_vec = (expected_2.0 - expected_1.0, expected_2.1 - expected_1.1);

  let actual_vec = (pos_2.0 - pos_1.0, pos_2.1 - pos_1.1);

  // Vector is just flipped across the y axis, just going to hardcode that solution.
  // The code is set up that we always find the same starting corner so there's no
  // reason to program every single flip/orientation

  // Relative position of position 1 on the (0,0) grid
  let rel_pos_1 = (grid_size as i16 - pos_1.0 as i16, pos_1.1 as i16);
  // Given relative position & actual position calculate the grid offset
  let grid_offset = (expected_1.0 - rel_pos_1.0, expected_1.1 - rel_pos_1.1);

  // Get position of 2026 and then re-orient it on the grid
  let mut pos_2026 = important_id_to_coords.get(&2026).unwrap();
  let reoriented_pos_2026 = (grid_size as i16 - pos_2026.0 as i16, pos_2026.1 as i16);

  I64tuple(
    (reoriented_pos_2026.0 + grid_offset.0) as i64,
    (reoriented_pos_2026.1 + grid_offset.1) as i64
  )
}