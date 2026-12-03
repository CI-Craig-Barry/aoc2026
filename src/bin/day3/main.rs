use std::cmp::min;
use std::mem::forget;
use std::time::Instant;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
  return utils::ExecDetails {
    day: 3,
    sample: include_bytes!("sample"),
    sample2: None,
    input: include_bytes!("input"),
    task1_function: task1,
    task2_function: task2,
    task1_sample_expected: 91,
    task1_input_expected: 275,
    task2_sample_expected: 196,
    task2_input_expected: 906,
  };
}

fn main() {
  utils::exec(&get_details());
}

struct Grid
{
  width: usize,
  height: usize,
  trees: Vec<bool>,
  tree_idxs: Vec<usize>
}

impl Grid
{
  fn idx_to_coord(&self, idx: usize) -> (i32, i32)
  {
    (
      (idx % self.width) as i32,
      (idx / self.height) as i32
    )
  }

  fn coord_to_idx(&self, coord: (i32, i32)) -> usize
  {
    (coord.0 as usize + (coord.1 as usize * self.width))
  }

  fn is_real_pos (&self, x: i32, y: i32) -> bool {
    x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32
  }

  fn has_tree(&self, x_pos: i32, y_pos: i32) -> bool
  {
    // No bounds checking
    let idx = self.coord_to_idx((x_pos, y_pos));
    return self.trees[idx];

    // With bounds checking
    // if(self.is_real_pos(x_pos, y_pos))
    // {
    //   let idx = self.coord_to_idx((x_pos, y_pos));
    //   return self.trees[idx];
    // }

    // false
  }
}

fn is_unrotated_square(grid: &Grid, x_pos: i32, y_pos: i32, size: usize) -> bool
{
    // let tr = (x_pos + size as i32, y_pos);
    // if(!grid.has_tree(tr.0, tr.1))
    // {
    //   return false;
    // }

    let br = (x_pos + size as i32, y_pos + size as i32);
    if(!grid.has_tree(br.0, br.1))
    {
      return false;
    }

    let bl = (x_pos, y_pos + size as i32);
    grid.has_tree(bl.0, bl.1)
}

// Given the top 2 indexes of a square (assumed trees & within the grid). Does this
// form a square on the grid (no validation done that bottom points are within the
// grid, must be managed by the caller
fn is_unrotated_square_given_top_idxs(grid: &Grid, idx1: usize, idx2: usize) -> bool
{
  assert!(idx1 < idx2);

  let size = idx2 - idx1;

  let br_idx = idx2 + (grid.width * size);
  if(!grid.trees[br_idx])
  {
    return false;
  }

  let bl_idx = idx1 + (grid.width * size);;
  grid.trees[bl_idx]
}

fn find_num_squares_from_tl_point(grid: &Grid, x_pos: i32, y_pos: i32) -> usize
{
  let mut count = 0;
  let possible_squares = min(grid.width - x_pos as usize - 1,
                             grid.height - y_pos as usize - 1);

  for size in 1i32..=possible_squares as i32
  {
    let tr = (x_pos + size, y_pos);
    if(!grid.has_tree(tr.0, tr.1))
    {
      continue;
    }
    let br = (x_pos + size, y_pos + size);
    if(!grid.has_tree(br.0, br.1))
    {
      continue;
    }
    let bl = (x_pos, y_pos + size);
    if(grid.has_tree(bl.0, bl.1))
    {
      count += 1;
    }
  }

  count
}

fn find_num_squares_from_tl_point_2(grid: &Grid, x_pos: i32, y_pos: i32) -> usize
{
  let mut count = 0;
  let possible_squares = (grid.width - x_pos as usize - 1) +
      (grid.height - y_pos as usize - 1);

  for size in 1i32..=possible_squares as i32
  {
    let num_tr_positions = size;
    let mut vec_to_tr = (size, 0);

    // For each possible top right position
    for _ in 0..num_tr_positions {
      let tr = (x_pos + vec_to_tr.0, y_pos + vec_to_tr.1);
      if(!grid.has_tree(tr.0, tr.1))
      {
        // Move diagonally towards bl of grid
        vec_to_tr = (vec_to_tr.0 - 1, vec_to_tr.1 + 1);
        continue;
      }
      let br = (tr.0 - vec_to_tr.1, tr.1 + vec_to_tr.0);
      if(!grid.has_tree(br.0, br.1))
      {
        // Move diagonally towards bl of grid
        vec_to_tr = (vec_to_tr.0 - 1, vec_to_tr.1 + 1);
        continue;
      }
      let bl = (x_pos - vec_to_tr.1, y_pos + vec_to_tr.0);
      if(grid.has_tree(bl.0, bl.1))
      {
        count += 1;
      }

      // Move diagonally towards bl of grid
      vec_to_tr = (vec_to_tr.0 - 1, vec_to_tr.1 + 1);
    }
  }

  count
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64
{
  let mut grid = Grid {
    width: 0,
    height: 1,
    trees: Vec::with_capacity(input.len()),
    tree_idxs: Vec::with_capacity(input.len())
  };

  let mut idx = 0;
  //Parse grid
  for &b in input {
    if b == b'#' {
      grid.tree_idxs.push(idx);
      grid.trees.push(true);
      idx += 1;
    } else if b == b'.' {
      grid.trees.push(false);
      idx += 1;
    } else if b == b'\n' {
      // Get grid width
      if grid.width == 0 {
        grid.width = idx;
      }

      grid.height += 1;
    }
  }

  let mut count = 0;
  //Iterate each square with a tree on it
  for (i, &root_idx) in grid.tree_idxs.iter().enumerate() {
    // let end_of_row_idx = ((root_idx / grid.width) + 1) * grid.width ;
    // The end of row given the max square size
    let grid_pos = grid.idx_to_coord(root_idx);
    let max_size = min(grid.width - grid_pos.0 as usize, grid.height - grid_pos.1 as usize);
    let end_max_square_idx = root_idx + max_size;

    //Iterate each other square with a tree on it until we hit the next row
    for &next_idx in grid.tree_idxs.iter().skip(i + 1) {
      if(next_idx >= end_max_square_idx) {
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
  let mut grid = Grid {
    width: 0,
    height: 1,
    trees: Vec::with_capacity(input.len()),
    tree_idxs: Vec::with_capacity(input.len())
  };

  //Parse grid
  for (idx, &b) in input.iter().enumerate() {
    match b {
      b'.' => grid.trees.push(false),
      b'#' => grid.trees.push(true),
      b'\n' => {
        // Get grid width
        if grid.width == 0 {
          grid.width = idx;
        }

        grid.height += 1;
      },
      _ => panic!("Unknown char: {}", b)
    }
  }

  let mut count = 0i64;
  for y in 0..grid.height {
    for x in 0..grid.width {
      if grid.has_tree(x as i32, y as i32) {
        count += find_num_squares_from_tl_point_2(&grid, x as i32, y as i32) as i64;
      }
    }
  }

  count
}