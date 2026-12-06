use std::cmp::min;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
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
  width: usize,
  stride: usize, // Length of row in input, width + 1 in practice
  height: usize,
  input: &'a [u8],
  tree_idxs: Vec<usize>
}

impl Grid<'_>
{
  fn idx_to_coord(&self, idx: usize) -> (i32, i32)
  {
    (
      (idx % self.stride) as i32,
      (idx / (self.height + 1)) as i32
    )
  }


  fn coord_to_idx(&self, coord: (i32, i32)) -> usize
  {
    coord.0 as usize + (coord.1 as usize * self.stride)
  }


  fn is_real_pos (&self, x: i32, y: i32) -> bool {
    x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32
  }

  fn has_tree(&self, x_pos: i32, y_pos: i32) -> bool
  {
    // Debug bounds check, shouldn't be required once validated
    assert!(self.is_real_pos(x_pos, y_pos), "Attempted to check for tree outside of grid {} {}", x_pos, y_pos);

    // No bounds checking, calling code must be correct
    let idx = self.coord_to_idx((x_pos, y_pos));
    self.input[idx] == b'#'
  }
}

// Given the top 2 indexes of a square (assumed trees & within the grid). Does this
// form a square on the grid (no validation done that bottom points are within the
// grid, must be managed by the caller
fn is_unrotated_square_given_top_idxs(grid: &Grid, idx1: usize, idx2: usize) -> bool
{
  assert!(idx1 < idx2);

  let size = idx2 - idx1;

  let br_idx = idx2 + (grid.stride * size);
  if grid.input[br_idx] != b'#'
  {
    return false;
  }

  let bl_idx = idx1 + (grid.stride * size);
  grid.input[bl_idx] == b'#'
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
  if !grid.has_tree(tr.0, tr.1)
  {
    return false;
  }

  let br = (tr.0 + vec_to_tr_clockwise.0, tr.1 + vec_to_tr_clockwise.1);
  if !grid.has_tree(br.0, br.1)
  {
    return false;
  }

  let bl = (tl.0 + vec_to_tr_clockwise.0, tl.1 + vec_to_tr_clockwise.1);
  grid.has_tree(bl.0, bl.1)
}

/// Find the number of rotated squares given the top left point position
fn find_num_rotated_squares_from_tl_point(grid: &Grid, x_pos: i32, y_pos: i32) -> usize
{
  let mut count = 0;

  // Left boundary, x_pos - delta_y > 0 to prevent overflowing grid to the left
  let max_y = min(grid.height, (y_pos + x_pos + 1) as usize);

  // Iterate each column from the maximum
  for y in y_pos..max_y as i32 {
    // Basic check that we can't exceed the right boundary
    let max_x_1 = grid.width as i32; // (right boundary)
    // Check that our points don't exceed the bottom of the grid, this works
    // because the br.y = y + (x - x_pos), so br.y can't exceed height
    let max_x_2 = x_pos + grid.height as i32 - y; //(bottom boundary)

    for x in (x_pos + 1)..min(max_x_1, max_x_2) {
      if is_diagonal_sq(grid, (x_pos, y_pos), (x, y)) {
        count += 1;
      }
    }
  }

  count
}


pub fn task1(input: &[u8]) -> i64
{
  let width = input.len().isqrt();
  let stride = width + 1;
  let height = (input.len() / stride) + 1;

  let mut grid = Grid {
    width,
    stride,
    height,
    input,
    tree_idxs: Vec::with_capacity((width * height) / 10)
  };

  //Parse grid
  for (idx, _b) in input.iter().enumerate().filter(|&(_, &b)| b == b'#') {
    grid.tree_idxs.push(idx);
  }

  let mut count = 0;
  //Iterate each square with a tree on it
  for (i, &root_idx) in grid.tree_idxs.iter().enumerate() {
    // let end_of_row_idx = ((root_idx / grid.width) + 1) * grid.width ;
    // The end of row given the max square size
    let grid_pos = grid.idx_to_coord(root_idx);
    // Find max size of the the square is the length to the nearest boundary
    // (only check down + right as those are the directions we are searching)
    let max_size = min(grid.width - grid_pos.0 as usize,
                       grid.height - grid_pos.1 as usize);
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
pub fn task2(input: &[u8]) -> i64 {
  let width = input.len().isqrt();
  let stride = width + 1;
  let height = (input.len() / stride) + 1;

  let grid = Grid {
    width,
    stride,
    height,
    input,
    tree_idxs: vec![] // Don't need for this problem
  };

  let mut count = 0i64;
  for y in 0..grid.height {
    for x in 0..grid.width {
      if grid.has_tree(x as i32, y as i32) {
        count += find_num_rotated_squares_from_tl_point(&grid, x as i32, y as i32) as i64;
      }
    }
  }

  count
}