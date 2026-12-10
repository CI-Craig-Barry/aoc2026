use std::cmp::min;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a, i32, i32> {
  return utils::ExecDetails {
    day: 3,
    samples: &[
      utils::Sample { data: include_bytes!("sample"), task1_expected: Some(91), task2_expected: Some(196) },
    ],
    input: include_bytes!("input"),
    task1_function: utils::Task::Ref(task1),
    task2_function: utils::Task::Ref(task2),
    task1_input_expected: 275,
    task2_input_expected: 906,
  };
}

#[allow(unused)]
fn main() {
  utils::exec(&get_details());
}

struct Grid<'a>
{
  width: i32,
  stride: i32, // Length of row in input, width + 1 in practice
  height: i32,
  input: &'a [u8],
  tree_idxs: Vec<i32>,
  tree_coords: Vec<(i32, i32)>
}

impl Grid<'_>
{
  #[inline]
  fn idx_to_coord(&self, idx: i32) -> (i32, i32)
  {
    (
      (idx % self.stride) as i32,
      (idx / self.stride) as i32
    )
  }


  #[inline]
  fn coord_to_idx(&self, coord: (i32, i32)) -> i32
  {
    coord.0 + (coord.1 * self.stride)
  }


  #[inline]
  fn has_tree(&self, x_pos: i32, y_pos: i32) -> bool
  {
    let idx = self.coord_to_idx((x_pos, y_pos));
    self.input[idx as usize] == b'#'
  }
}

// Given the top 2 indexes of a square (assumed trees & within the grid). Does this
// form a square on the grid (no validation done that bottom points are within the
// grid, must be managed by the caller
fn is_unrotated_square_given_top_idxs(grid: &Grid, idx1: i32, idx2: i32) -> bool
{
  assert!(idx1 < idx2);

  let size = idx2 - idx1;

  let br_idx = idx2 + (grid.stride * size);
  if grid.input[br_idx as usize] != b'#'
  {
    return false;
  }

  let bl_idx = idx1 + (grid.stride as i32 * size);
  grid.input[bl_idx as usize] == b'#'
}

/// Given the top-left & top-right points of a square determine if the grid
/// contains a full square with rotation support
fn is_diagonal_sq(
  grid: &Grid,
  tl: (i32, i32),
  tr: (i32, i32)
) -> bool
{
  let vec_to_tr = (tr.0 - tl.0, tr.1 - tl.1);
  let vec_to_tr_clockwise = (-vec_to_tr.1, vec_to_tr.0);
  // Skip checking if tr tree exists, caller will do it

  let br = (tr.0 + vec_to_tr_clockwise.0, tr.1 + vec_to_tr_clockwise.1);
  if !grid.has_tree(br.0, br.1)
  {
    return false;
  }

  let bl = (tl.0 + vec_to_tr_clockwise.0, tl.1 + vec_to_tr_clockwise.1);
  // Calling code
  grid.has_tree(bl.0, bl.1)
}


pub fn task1(input: &[u8]) -> i32
{
  let size = input.len().isqrt() as i32;
  let stride = size + 1;

  let mut grid = Grid {
    width: size,
    stride,
    height: size,
    input,
    tree_coords: vec![],
    tree_idxs: Vec::with_capacity((size * size) as usize / 10)
  };

  //Parse grid
  for (idx, _b) in input.iter().enumerate().filter(|&(_, &b)| b == b'#') {
    grid.tree_idxs.push(idx as i32);
  }

  let mut count = 0;
  //Iterate each square with a tree on it
  for (i, &root_idx) in grid.tree_idxs.iter().enumerate() {
    // let end_of_row_idx = ((root_idx / grid.width) + 1) * grid.width ;
    // The end of row given the max square size
    let grid_pos = grid.idx_to_coord(root_idx);
    // Find max size of the the square is the length to the nearest boundary
    // (only check down + right as those are the directions we are searching)
    let max_size = min(grid.width - grid_pos.0,
                       grid.height - grid_pos.1);
    let end_max_square_idx = root_idx + max_size;

    //Iterate each other square with a tree on it until we hit the next row
    for &next_idx in grid.tree_idxs.iter().skip(i + 1) {
      if next_idx >= end_max_square_idx {
        break;
      }

      if is_unrotated_square_given_top_idxs(&grid, root_idx, next_idx) {
        count += 1;
      }
    }
  };

  count
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i32 {
  let size = input.len().isqrt() as i32;
  let stride = size + 1;

  // Store only coordinates of the actual trees
  let mut tree_coords = Vec::with_capacity(1024);
  for (idx, _b) in input.iter().enumerate().filter(|&(_, &b)| b == b'#') {
    tree_coords.push((
      (idx as i32 % stride),
      (idx as i32 / stride)
    ));
  }

  let grid = Grid {
    width: size,
    stride,
    height: size,
    input,
    tree_idxs: vec![],
    tree_coords,
  };

  // Perform double iterator search on only tree positions, skips all empty spaces
  // the 2nd iterator can finish early after a specific y limit & we can early-fail
  // coordinates to the -x of the first iterator as that will just produce duplicates
  // on the +x
  let num_idxs = grid.tree_coords.len();
  let mut count = 0;
  for i1 in 0..num_idxs {
    let c1 = &grid.tree_coords[i1];
    let max_y = size.min(c1.0 + c1.1);

    for i2 in i1+1..num_idxs {
      let c2 = &grid.tree_coords[i2];

      // If we break this y limit all squares fall outside the bounds, we
      // can skip the rest of this iteration
      if c2.1 > max_y {
        break;
      }
      // No need to check y axis as that will always be true as coordiantes
      // are passed left-to-right line by line & i2 is always ahead of i1. Otherwise
      // we only do the check if c2.x > c1.x so we are only finding squares in one
      // direction & not dealing with duplicates
      else if c2.0 > c1.0 && c2.1 + (c2.0 - c1.0) < size as i32 {
        count += if is_diagonal_sq(&grid, *c1, *c2) { 1 } else { 0 }
      }
    }
  }

  count
}