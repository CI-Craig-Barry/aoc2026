use std::cmp::min;
use std::mem::forget;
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
    task2_input_expected: -1,
  };
}

fn main() {
  utils::exec(&get_details());
}

struct Grid
{
  width: usize,
  height: usize,
  trees: Vec<bool>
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
    if(self.is_real_pos(x_pos, y_pos))
    {
      let idx = self.coord_to_idx((x_pos, y_pos));
      return self.trees[idx];
    }

    false
  }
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
    trees: Vec::with_capacity(input.len())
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
        count += find_num_squares_from_tl_point(&grid, x as i32, y as i32) as i64;
      }
    }
  }

  count as i64
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
  let mut grid = Grid {
    width: 0,
    height: 1,
    trees: Vec::with_capacity(input.len())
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