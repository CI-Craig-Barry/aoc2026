use std::cmp::PartialEq;
use std::collections::{BTreeMap, HashMap};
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
  coefficients: BTreeMap<Uid, f64>,
  rhs: f64
}

impl GaussianRow {
  fn normalize(&mut self, col: Uid) {
    let pivot_val = *self.coefficients.get(&col).unwrap();

    for coeff in &mut self.coefficients {
      *coeff.1 /= pivot_val;
    }
    self.rhs /= pivot_val;
  }

  fn eliminate_cols(&mut self, col: Uid, pivot_row: &GaussianRow) {
    let factor = self.coefficients[&col];

    for (col_idx, pivot_coefficient) in &pivot_row.coefficients {
      let cur = *self.coefficients.get(col_idx).unwrap_or(&0.0);
      let new_val = cur - (factor * pivot_coefficient);
      if new_val.abs() < 1e-10 {
        self.coefficients.remove(col_idx);
      } else {
        self.coefficients.insert(*col_idx, new_val);
      }
    }

    self.rhs -= factor * pivot_row.rhs;
  }
}

fn make_gaussian_row(
  key: Uid,
  instruction: &InstructionKind,
  coordinate: u8 // 0 for x axis, 1 for y axis
) -> GaussianRow {
  //This stores a mapping of key -> coefficient, i.e. if the equation is
  // 2 * RDJ + 3 * CHR = 5, then we will store coefficients[id of RDJ] = 2 & coefficients[id of CHR] = 3
  let mut coefficients = BTreeMap::new();
  coefficients.insert(key, 1f64);

  let rhs;
  let pick = |x: i32, y: i32| if coordinate == 0 { x } else { y } as f64;

  match instruction {
    InstructionKind::At { x, y } => {
      // Set equation as 1*key = x|y
      rhs = pick(*x, *y);
    },
    InstructionKind::AtRelative { src, x, y } => {
      // Set equation as 1*key - 1*src = x|y
      coefficients.insert(*src, -1f64);
      rhs = pick(*x, *y);
    },
    InstructionKind::IsBetween { a, b } => {
      // Set equation as 1*key - (1/2)*a - (1/2)*b = 0
      coefficients.insert(*a, -0.5f64);
      coefficients.insert(*b, -0.5f64);
      rhs = 0f64;
    },
    _ => unreachable!("Unrecognized instruction kind")
  }

  GaussianRow { coefficients, rhs }
}

/// Use gaussian elimination to solve a system of linear equations, this particular version
/// uses sparsity so we don't need to have a like 800x800 matrix and loop over a massive
/// amount of zeros
fn gauss_jordan_sparse_solve(rows : &mut Vec<GaussianRow>, num_cols: usize,  target: Uid) -> i64 {
  let mut pivot_row_idx = 0;
  let mut target_row_idx = -1i32;
  let num_rows = rows.len();

  // Iterate each column (which represents coefficients for a specific variable)
  for col in 0..num_cols {
    // Solve complete
    if pivot_row_idx >= num_rows {
      break;
    }

    // Calculate pivot, this is the row that contains the variable (i.e. column) that
    // we want to pivot. We should pick the one with the lowest number of zeros in the row
    // to make it solving easier
    let mut best_row_idx = -1i32;
    let mut min_num_nonzeros = u16::MAX;
    for (idx, row) in rows[pivot_row_idx..num_rows].iter().enumerate() {
      // Check if row contains the coefficient
      let coeff = *row.coefficients.get(&(col as Uid)).unwrap_or(&0f64);
      if coeff.abs() >= 1e-10 {
        let num_nonzeros = row.coefficients.len();
        if num_nonzeros < min_num_nonzeros.into() {
          min_num_nonzeros = num_nonzeros as u16;
          // Add back pivot_row_idx because the index is relative to the slice
          best_row_idx = idx as i32 + pivot_row_idx as i32;
        }
      }
    }

    // No pivot found, therefore this variable is unsolvable, only an issue
    // if its out actual target we are trying to solve for
    if best_row_idx == -1 {
      if col as Uid == target {
        panic!("Target variable unsolvable")
      }
      // Ignore variable & skip to next
      continue;
    }

    // Swap pivot row with best row
    rows.swap(pivot_row_idx, best_row_idx as usize);
    // If this is the variable we are targeting, keep track of where it lands
    if col as Uid == target {
      target_row_idx = pivot_row_idx as i32;
    }

    // Normalize the row to the coefficient of the column we are on
    let pivot_row = &mut rows[pivot_row_idx];
    pivot_row.normalize(col as Uid);

    // Iterator magic to split around the pivot row to prevent borrow checker issues
    let (above, below_and_pivot) = rows[..num_rows].split_at_mut(pivot_row_idx);
    let (pivot_row, below) = below_and_pivot.split_first_mut().unwrap();
    // Eliminate step to remove column from all other rows
    for row in above.iter_mut().chain(below.iter_mut()) {
      // This can't be the pivot row & is needs to actually have the relevant coefficient
      if !row.coefficients.contains_key(&(col as Uid)) {
        continue;
      }

      row.eliminate_cols(col as Uid, &pivot_row);
    }

    // Exit check, only works if we've identified the target row
    // (i.e. found the pivot for the column of the target).
    // Basically checking if we solved the target variable
    if target_row_idx != -1 {
      let target_row = &rows[target_row_idx as usize];

      // If only 1 coefficient left then its solved
      if target_row.coefficients.len() == 1
      {
        // Sanity check that the remaining coefficient is the correct one
        assert_eq!(target, *target_row.coefficients.iter().next().unwrap().0 as Uid);
        return target_row.rhs.round() as i64;
      }
    }

    pivot_row_idx += 1;
  }

  panic!("Target variable depends on unsolvable variables")
}

/// Every definition (including repeated keys) is a linear equation over node
/// positions; X is whatever value the whole system forces.
pub fn task2(input: &[u8]) -> I64tuple {
  let (dictionary, instructions) = parse_with_duplicates(input);
  let target = dictionary[b"X".as_slice()];
  let num_cols = dictionary.len();

  let mut gaussian_rows_x = instructions.iter()
    .map(|(key, instruction)| make_gaussian_row(*key, &instruction.kind, 0))
    .collect();

  let mut gaussian_rows_y = instructions.iter()
    .map(|(key, instruction)| make_gaussian_row(*key, &instruction.kind, 1))
    .collect();

  let target_x = gauss_jordan_sparse_solve(&mut gaussian_rows_x, num_cols, target);
  let target_y = gauss_jordan_sparse_solve(&mut gaussian_rows_y, num_cols, target);

  I64tuple(target_x, target_y)
}
