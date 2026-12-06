use std::cmp::min;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
  return utils::ExecDetails {
    day: 2,
    samples: &[
      utils::Sample { data: include_bytes!("sample"), task1_expected: Some(16), task2_expected: Some(32) },
    ],
    input: include_bytes!("input"),
    task1_function: utils::Task::Ref(task1),
    task2_function: utils::Task::Ref(task2),
    task1_input_expected: 3225,
    task2_input_expected: 5455,
  };
}

#[allow(unused)]
fn main() {
  utils::exec(&get_details());
}

const MAX_WAYPOINTS: usize = 6;

// Compile-time compute array to convert ascii symbols to position indices
const CHAR_TO_WAYPOINT_IDX: [u8; 256] = {
  let mut position_table = [0; 256];
  position_table[b'r' as usize] = 0;
  position_table[b'o' as usize] = 1;
  position_table[b'y' as usize] = 2;
  position_table[b'g' as usize] = 3;
  position_table[b'b' as usize] = 4;
  position_table[b'v' as usize] = 5;
  position_table
};

const fn build_wrap_table() -> [[u8; MAX_WAYPOINTS]; MAX_WAYPOINTS]
{
  let mut lookup = [[0; MAX_WAYPOINTS]; MAX_WAYPOINTS];
  let mut i = 0;

  while i < MAX_WAYPOINTS {
    let mut j = 0;
    while j < MAX_WAYPOINTS {
      if i >= j {
        lookup[i][j] = 1;
      } else {
        lookup[i][j] = 0;
      }
      j += 1
    }

    i += 1
  }
  lookup
}

const WRAP_TABLE: [[u8; MAX_WAYPOINTS]; MAX_WAYPOINTS] = build_wrap_table();

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
  let mut wraps = 0u16;
  let mut prev = 0usize;
  for &b in input {
    let cur = CHAR_TO_WAYPOINT_IDX[b as usize] as usize;
    unsafe {
      wraps += *WRAP_TABLE.get_unchecked(prev).get_unchecked(cur) as u16;
    }
    prev = cur;
  }

  (wraps * MAX_WAYPOINTS as u16 + prev as u16) as i64
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
  let mut visits_remaining = [0; MAX_WAYPOINTS];
  let num_steps = input.len();

  // Calculate number of times we can visit each waypoint by its index
  for b in input {
    visits_remaining[CHAR_TO_WAYPOINT_IDX[*b as usize] as usize] += 1;
  }

  // The next best movement would be the max distance back to our current position,
  // start the search from here
  let mut waypoint_idx: usize = 0usize;
  let mut dist = MAX_WAYPOINTS as i32;
  let mut total_dist = 0i32;

  //From current position, find next best position. Next best position is always the
  //one previous to the current
  for j in 0..MAX_WAYPOINTS {
    // If this is the best spot, we are also going to continue staying here
    // until we are forced to move again, so consume all remaining visits.
    // Otherwise we'll never visit it & we can move to next one
    if visits_remaining[waypoint_idx] > 0 {
      let remaining = visits_remaining[waypoint_idx];
      visits_remaining[waypoint_idx] = 0;
      // Distance to get here plus remaining stays returning to same waypoint
      total_dist += dist + ((remaining - 1) * MAX_WAYPOINTS as i32);
      dist = (MAX_WAYPOINTS - 1) as i32;
      waypoint_idx = min(waypoint_idx.wrapping_sub(1), MAX_WAYPOINTS - 1);
      continue;
    }

    waypoint_idx = min(waypoint_idx.wrapping_sub(1), MAX_WAYPOINTS - 1);
    dist -= 1;
  }

  return total_dist as i64;
}