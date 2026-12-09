use std::cmp::PartialEq;
use std::collections::HashMap;
use aoc2026::{sample_utils, utils};
use aoc2026::sample_utils::StringConsumer;

#[derive(PartialEq)]
#[derive(Debug)]
pub struct I64tuple(pub i64, pub i64);

impl std::fmt::Display for I64tuple {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "({},{})", self.0, self.1)
  }
}

pub fn get_details<'a>() -> utils::ExecDetails<'a, I64tuple, I64tuple> {
  return utils::ExecDetails {
    day: 7,
    samples: &[
      utils::Sample { data: include_bytes!("sample"), task1_expected: Some(I64tuple(10185,13797)), task2_expected: None },
    ],
    input: include_bytes!("input"),
    task1_function: utils::Task::Ref(task1),
    task2_function: utils::Task::Ref(task2),
    task1_input_expected: I64tuple(12663, 19080),
    task2_input_expected: I64tuple(17132, 18989),
  };
}

#[allow(unused)]
fn main() {
  utils::exec(&get_details());
}

// Maps string to uuid for easier lookups
type IdLookup<'a> = HashMap<&'a [u8], Uid>;
type IdToInstruction = [Instruction; 1000];

type Uid = u16;

pub struct Instruction {
  dependencies: [Uid; 2],
  num_dependencies: usize,
  position: (i32, i32),
  kind: InstructionKind,
}

impl Instruction {
  fn compute_position(
    &self,
    instructions: &IdToInstruction
  ) -> (i32, i32) {
    match self.kind {
      InstructionKind::At {x, y} => (x, y),
      InstructionKind::IsBetween { a, b } => {
        let a_pos = instructions[a as usize].position;
        let b_pos = instructions[b as usize].position;

        // Sanity check execution order
        assert_ne!(a_pos.0, i32::MIN);
        assert_ne!(a_pos.1, i32::MIN);
        assert_ne!(b_pos.0, i32::MIN);
        assert_ne!(b_pos.1, i32::MIN);

        ((a_pos.0 + b_pos.0) / 2,  (a_pos.1 + b_pos.1) / 2)
      },
      InstructionKind::AtRelative { src, x, y } => {
        let src_pos = instructions[src as usize].position;

        // Sanity check execution order
        assert_ne!(src_pos.0, i32::MIN);
        assert_ne!(src_pos.1, i32::MIN);

        (src_pos.0 + x, src_pos.1 + y)
      },
      InstructionKind::None => unreachable!("Cannot process NONE instruction")
    }
  }
}

pub enum InstructionKind {
  #[allow(dead_code)]
  None,
  At {
    x: i32,
    y: i32,
  },
  AtRelative {
    src: Uid,
    x: i32,
    y: i32
  },
  IsBetween {
    a: Uid,
    b: Uid
  },
}

fn get_id<'a>(dictionary: &mut IdLookup<'a>, key: &'a [u8]) -> Uid
{
  assert_ne!(key.len(), 0);

  let next_id = dictionary.len() as Uid;
  *dictionary.entry(key).or_insert(next_id)
}

fn parse_instruction<'a>(
  consumer: &mut StringConsumer<'a>,
  dictionary: &mut IdLookup<'a>,
) -> Instruction
{
  let num_dependencies;
  let mut key_dependencies = [Uid::MAX; 2];

  consumer.skip(" is ".len());
  let instruction_char = consumer.next();
  let instruction_kind = match instruction_char {
    // Position
    b'+' | b'-' => {
      let sign = if instruction_char == b'-' { -1 } else { 1 };
      let x = consumer.next_i32() * sign;
      consumer.skip(",".len());
      let sign = if consumer.next() == b'-' { -1 } else { 1 };
      let y = consumer.next_i32() * sign;

      consumer.skip(" from ".len());
      let source = consumer.consume_bytes_until_char(b'\n');
      let source_id = get_id(dictionary, source);

      key_dependencies[0] = source_id;
      num_dependencies = 1;

      InstructionKind::AtRelative {
        src: source_id,
        x,
        y
      }
    },
    // Between
    b'b' => {
      consumer.skip("etween ".len());
      let from = consumer.consume_bytes_until_char(b' ');
      let from_key = get_id(dictionary, from);
      consumer.skip(" and ".len());
      let to = consumer.consume_bytes_until_char(b'\n');
      let to_key = get_id(dictionary, to);

      key_dependencies[0] = from_key;
      key_dependencies[1] = to_key;
      num_dependencies = 2;

      InstructionKind::IsBetween { a: from_key, b: to_key}
    }
    // At
    b'a' => {
      consumer.skip("t ".len());
      let x = consumer.next_i32();
      consumer.skip(",".len());
      let y = consumer.next_i32();

      num_dependencies = 0;

      InstructionKind::At { x, y }
    },
    _ => panic!("Unrecognized char {}", instruction_char)
  };

  // Skip newline to go to next line
  consumer.skip("\n".len());

  Instruction {
    dependencies: key_dependencies,
    num_dependencies,
    position: (i32::MIN, i32::MIN),
    kind: instruction_kind,
  }
}

// Parses input & immediately skips any duplicate keys, stores IDs by their key
fn parse_ignore_duplicates(input: &[u8]) -> (IdLookup<'_>, IdToInstruction) {
  let mut dictionary: IdLookup = HashMap::with_capacity(1000);
  get_id(&mut dictionary, b"SHOVEL"); // Hardcode shovel 0 ID
  get_id(&mut dictionary, b"X"); // Hardcode X to 1 ID

  let mut consumer = sample_utils::StringConsumer::from_bytes(input);
  let mut instructions: IdToInstruction = unsafe { std::mem::zeroed() };

  while !consumer.is_end() {
    let key = consumer.consume_bytes_until_char(b' ');
    let key_id = get_id(&mut dictionary, key);

    // Skip processing duplicates
    if !matches!(instructions[key_id as usize].kind, InstructionKind::None) {
      consumer.consume_until_char(b'\n');
      consumer.skip(1);
      continue;
    }

    let instruction = parse_instruction(&mut consumer, &mut dictionary);

    // Overwrites in the case of duplicate keys
    instructions[key_id as usize] = instruction
  }

  (dictionary, instructions)
}

// Parses input & stores all in their processed order rather than being lookupable
// via their keys. This will also return the key of the 'X' variable & the number
// of unique variables
fn parse_with_duplicates(input: &[u8]) -> (IdLookup<'_>, Vec<(Uid, Instruction)>) {
  let mut dictionary: IdLookup = HashMap::with_capacity(1000);
  get_id(&mut dictionary, b"SHOVEL"); // Hardcode shovel 0 ID
  get_id(&mut dictionary, b"X"); // Hardcode X to 1 ID

  let mut consumer = sample_utils::StringConsumer::from_bytes(input);
  let mut instructions = Vec::with_capacity(1000) ;

  while !consumer.is_end() {
    let key = consumer.consume_bytes_until_char(b' ');
    let key_id = get_id(&mut dictionary, key);

    let instruction = parse_instruction(&mut consumer, &mut dictionary);

    instructions.push((key_id, instruction));
  }

  (dictionary, instructions)
}

fn dfs_process(
  id: usize,
  instructions: &mut IdToInstruction
) {
  // Already processed (shared dependency)
  if instructions[id].position.0 != i32::MIN {
    return;
  }

  // Iterate to leaves first, process after
  let (deps, num_deps) = (instructions[id].dependencies, instructions[id].num_dependencies);
  for &dep in &deps[..num_deps] {
    dfs_process(dep as usize, instructions);
  }

  instructions[id].position = instructions[id].compute_position(instructions);
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> I64tuple {
  let (dictionary, mut instructions) = parse_ignore_duplicates(input);
  // Sanity check
  assert_eq!(dictionary[b"SHOVEL".as_slice()], 0);
  assert_eq!(dictionary[b"X".as_slice()], 1);

  dfs_process(0, &mut instructions);

  let shovel_val = instructions[0].position;
  I64tuple(shovel_val.0 as i64, shovel_val.1 as i64)
}

struct GaussianRow {
  /// Sparse coefficients as (column, value), kept sorted by column.
  /// i.e. 2 * RDJ + 3 * CHR = 5 is stored as [(id of RDJ, 2), (id of CHR, 3)]
  coefficients: Vec<(Uid, f32)>,
  rhs: (f32, f32)
}

const EPSILON: f32 = 1e-7;

impl GaussianRow {
  #[inline]
  fn get(&self, col: Uid) -> Option<f32> {
    self.coefficients.iter().find(|(c, _)| *c == col).map(|(_, v)| *v)
  }


  fn eliminate(
    &mut self,
    col: Uid,
    factor: f32,
    pivot: &GaussianRow,
    temp: &mut Vec<(Uid, f32)>,
    mut on_new: impl FnMut(Uid),
  ) {
    // Clear temp array, we will fill this array with the new coefficients
    // for this row & then swap it at the end. This is to eliminate the complexity
    // of fill-in adding coefficients to the row, we iterate in order so we don't
    // need to re-sort the temp every time
    temp.clear();
    let mut self_idx = 0;
    let mut pivot_idx = 0;

    // Iterate all coefficients on both rows. The
    while self_idx < self.coefficients.len() || pivot_idx < pivot.coefficients.len() {
      let s_variable_id = self.coefficients.get(self_idx).map_or(Uid::MAX, |e| e.0);
      let p_variable_id = pivot.coefficients.get(pivot_idx).map_or(Uid::MAX, |e| e.0);

      // Only this row contains the coefficient, can't be eliminated, keep as-is
      if s_variable_id < p_variable_id {
        temp.push(self.coefficients[self_idx]);
        self_idx += 1;
      }
      // Only the pivot contains this coefficient, this will cause fill-in
      else if p_variable_id < s_variable_id {
        if p_variable_id != col {
          temp.push((p_variable_id, -factor * pivot.coefficients[pivot_idx].1));
          on_new(p_variable_id);
        }
        pivot_idx += 1;
      }
      // Both rows contain this coefficient, we can eliminate them
      else
      {
        let v = self.coefficients[self_idx].1 - factor * pivot.coefficients[pivot_idx].1;
        if s_variable_id != col && v.abs() >= EPSILON {
          temp.push((s_variable_id, v));
        }
        self_idx += 1;
        pivot_idx += 1;
      }
    }

    // Swap coefficients out for the temp array
    std::mem::swap(&mut self.coefficients, temp);

    self.rhs.0 -= factor * pivot.rhs.0;
    self.rhs.1 -= factor * pivot.rhs.1;
  }
}

fn make_gaussian_row(
  key: Uid,
  instruction: &InstructionKind,
) -> GaussianRow {
  let mut coefficients = Vec::with_capacity(3);
  coefficients.push((key, 1f32));

  let rhs;

  match instruction {
    InstructionKind::At { x, y } => {
      // Set equation as 1*key = x|y
      rhs = (*x as f32, *y as f32);
    },
    InstructionKind::AtRelative { src, x, y } => {
      // Set equation as 1*key - 1*src = x|y
      // Add coefficient in sorted order
      if *src > key {
        coefficients.push((*src, -1f32));
      }
      else {
        coefficients.insert(0, (*src, -1f32))
      }
      rhs = (*x as f32, *y as f32);
    },
    InstructionKind::IsBetween { a, b } => {
      // Set equation as 1*key - (1/2)*a - (1/2)*b = 0
      coefficients.push((*a, -0.5f32));
      coefficients.push((*b, -0.5f32));

      // Sort coefficients by key order
      coefficients.sort_unstable_by_key(|e| e.0);
      rhs = (0f32, 0f32);
    },
    _ => unreachable!("Unrecognized instruction kind")
  }

  // Sort columns in variable order, makes elimination easier
  // (& there's only 3 variables max so this isn't very expensive)


  GaussianRow { coefficients, rhs }
}

/// Sparse forward elimination solving only for `target`. Every other column is
/// eliminated first (X last), using a column -> rows index so each step only
/// touches the rows that actually contain the column. Afterwards any remaining
/// non-empty row is of the form c * X = rhs.
fn gauss_sparse_solve(rows: &mut [GaussianRow], num_cols: usize, target: Uid) -> (i64, i64) {

  // Map which variables are contains in which rows, makes lookup very fast
  // when determining a pivot (i.e. variable_in_rows[x] returns which rows contain a non-zero
  // x coefficient)
  let mut variables_in_rows = vec![Vec::new(); num_cols];
  for (idx, row) in rows.iter().enumerate() {
    for &(variable_id, _) in &row.coefficients {
      variables_in_rows[variable_id as usize].push(idx as u32);
    }
  }

  // Marks which rows are active
  let mut active = vec![true; rows.len()];
  // Re-usable temp for elimination
  let mut temp = Vec::new();
  let mut pivot = GaussianRow { coefficients: Vec::new(), rhs: (0.0, 0.0) };

  // Iterate over each column in order (i.e. each variable)
  for col in 0..num_cols {
    // This is the target, skip it for now. We do this so we can solve the target as the last
    // active row which will mean it is the first one to be resolved when we do the bottom-up
    // pass to solve
    if col as Uid == target {
      continue;
    }

    // Gets a mutable reference without annoying the borrow checker. This is alright
    // as the column is eliminated after this check and we don't need the lookup any more
    let rows_with_variable = std::mem::take(&mut variables_in_rows[col]);
    let col = col as Uid;

    // Find an active row that contains a non-zero value with the current column,
    // we also prioritize the row with the least number of non-zeros as that requires
    // the least elimination & has the least chance of fill-in
    let mut best_idx = u32::MAX;
    let mut best_len = usize::MAX;
    for &row_idx in &rows_with_variable {
      let row = &rows[row_idx as usize];
      let row_len = row.coefficients.len();

      if active[row_idx as usize] &&
          row_len < best_len &&
          row.get(col).is_some()
      {
        best_idx = row_idx;
        best_len = row_len;
      }
    }

    // If no row contains a non-zero for this variable then its free & we skip it
    if best_idx == u32::MAX {
      continue;
    }

    active[best_idx as usize] = false;
    // Copy the pivot row out so we can mutate other rows freely
    pivot.coefficients.clear();
    pivot.coefficients.extend_from_slice(&rows[best_idx as usize].coefficients);
    pivot.rhs = rows[best_idx as usize].rhs;
    let pivot_val = pivot.get(col).unwrap();

    // Elimination step, this is the main part of gaussian elimination. The main idea
    // here is that we are trying to zero out the lower triangle of the matrix, we are iterating
    // over columns so we do this one column at a time. We take the current column and we want
    // every row below us to have a non-zero in the current column, they should already have
    // zeros in all previous columns due to previous iterations. The basic idea is we perform the following
    // calculation on each column of the row: coeff[i] - f * pivot_coeffs[i] where f = coeffs[col] / pivot_val.
    // This will keep the integrity of the equation but the value of f is set in such a way it will cancel
    // out the variable leading to a zero value. However this can cause 'fill-in' where we add variables
    // right of the column we are filling in, this is fine & expected but it does mess with our data
    // structures (hence we use a temp array to write the new values & swap them out). Basically once
    // this is achieved the we will have a matrix that looks like this (small example):
    // | * * * * | * \
    // | _ * * * | * \
    // | _ _ * * | * \
    // | _ _ _ * | * \
    // Therefore the bottom row would be something like 3x = 9, therefore we know x is 3 & we can
    // substitute moving upwards to solve every variable as there is only 1 additional unknown
    // added each column
    for &row_idx in &rows_with_variable {
      // Skip rows that are in-active, you can think of these as rows in the matrix
      // that are above us in the matrix. We don't actually swap rows so the active
      // row keeps track of this as we go
      if !active[row_idx as usize] {
        continue;
      }

      let row = &mut rows[row_idx as usize];
      // If this row contains the coefficient value
      if let Some(value) = row.get(col) {
        row.eliminate(col,
                      value / pivot_val,
                      &pivot,
                      &mut temp,
                      |col| variables_in_rows[col as usize].push(row_idx)
        );
      }
    }
  }

  // All that's left in active rows is X
  for (row, _) in rows.iter().zip(&active).filter(|(row, a)| **a && !row.coefficients.is_empty()) {
    assert_eq!(row.coefficients.len(), 1);
    let (c, v) = row.coefficients[0];
    assert_eq!(c, target);
    return ((row.rhs.0 / v).round() as i64, (row.rhs.1 / v).round() as i64);
  }

  panic!("Target variable unsolvable")
}

/// Every definition (including repeated keys) is a linear equation over node
/// positions; X is whatever value the whole system forces.
pub fn task2(input: &[u8]) -> I64tuple {
  let (dictionary, instructions) = parse_with_duplicates(input);
  let target = dictionary[b"X".as_slice()];
  let num_cols = dictionary.len();

  let mut gaussian_rows: Vec<GaussianRow> = instructions.iter()
    .map(|(key, instruction)| make_gaussian_row(*key, &instruction.kind))
    .collect();

  let target = gauss_sparse_solve(&mut gaussian_rows, num_cols, target);

  I64tuple(target.0, target.1)
}
