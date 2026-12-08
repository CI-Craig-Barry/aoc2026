use std::cmp::PartialEq;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use aoc2026::{sample_utils, utils};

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
type IdLookup = HashMap<String, u64>;
type IdToInstruction = HashMap<u64, Instruction>;

pub struct Instruction {
  dependencies: Vec<u64>,
  position: (i32, i32),
  kind: InstructionKind,
}

pub enum InstructionKind {
  At {
    x: i32,
    y: i32,
  },
  AtRelative {
    src: u64,
    x: i32,
    y: i32
  },
  IsBetween {
    a: u64,
    b: u64
  },
}

/// Resolves the topological execution order for `start` and all its dependencies.
/// `deps[u]` contains the IDs that node `u` depends on (`dep` must run before `u`).
/// Resolves the topological execution order for `start` and all its known dependencies.
/// Dependencies not present in `instructions` are treated as already satisfied and ignored.
pub fn topological_sort(
  instructions: &HashMap<u64, Instruction>,
  start: u64,
) -> Result<Vec<u64>, String> {
  if !instructions.contains_key(&start) {
    return Err(format!("Start instruction ID {} not found", start));
  }

  // Traverse backward from start, collecting only dependencies that exist in the map
  let mut required = HashSet::new();
  let mut visit_queue = VecDeque::new();
  required.insert(start);
  visit_queue.push_back(start);

  while let Some(id) = visit_queue.pop_front() {
    let inst = &instructions[&id];

    for &dep_id in &inst.dependencies {
      if instructions.contains_key(&dep_id) && required.insert(dep_id) {
        visit_queue.push_back(dep_id);
      }
    }
  }

  // Build forward edge map
  let mut forward_adj: HashMap<u64, Vec<u64>> = HashMap::with_capacity(required.len());
  let mut in_degree: HashMap<u64, usize> = HashMap::with_capacity(required.len());

  for &id in &required {
    in_degree.entry(id).or_insert(0);
    let inst = &instructions[&id];

    for &dep_id in &inst.dependencies {
      if required.contains(&dep_id) {
        forward_adj.entry(dep_id).or_default().push(id);
        *in_degree.entry(id).or_insert(0) += 1;
      }
    }
  }

  // Setup queue with nodes that have 0 unresolved dependencies
  let mut queue = VecDeque::new();
  for (&id, &deg) in &in_degree {
    if deg == 0 {
      queue.push_back(id);
    }
  }

  // Process the queue
  let mut order = Vec::with_capacity(required.len());
  while let Some(id) = queue.pop_front() {
    order.push(id);

    if let Some(dependents) = forward_adj.get(&id) {
      for &dependent_id in dependents {
        if let Some(deg) = in_degree.get_mut(&dependent_id) {
          *deg -= 1;
          if *deg == 0 {
            queue.push_back(dependent_id);
          }
        }
      }
    }
  }

  // Check no circular dependencies exist
  assert_eq!(order.len(), required.len(), "Circular dependency");

  Ok(order)
}

fn get_id(dictionary: &mut IdLookup, str: &str) -> u64
{
  assert_ne!(str.len(), 0);

  if dictionary.contains_key(str) {
    return dictionary[str];
  }

  let next_id = dictionary.len() as u64;
  dictionary.insert(str.into(), next_id);
  next_id
}

/// A second definition of an already-defined key; both definitions must agree.
type Constraint = (u64, InstructionKind);

fn parse_inputs(input: &[u8]) -> (IdLookup, IdToInstruction, Vec<Constraint>) {
  let mut dictionary: IdLookup = HashMap::with_capacity(2000);
  get_id(&mut dictionary, "SHOVEL"); // Hardcode shovel to zero ID
  let mut consumer = sample_utils::StringConsumer::from_bytes(input);

  let mut instructions: IdToInstruction = HashMap::with_capacity(2000);
  let mut constraints: Vec<Constraint> = Vec::new();

  while !consumer.is_end() {
    let key = consumer.consume_until_char(' ');
    let key_id = get_id(&mut dictionary, &key);

    let mut key_dependencies = Vec::with_capacity(2);

    consumer.skip(" is ".len());
    let instruction_char = consumer.next();
    let instruction_kind = match instruction_char {
      // Position
      '+' | '-' => {
        let sign = if instruction_char == '-' { -1 } else { 1 };
        let x = consumer.next_i32() * sign;
        consumer.skip(",".len());
        let sign = if consumer.next() == '-' { -1 } else { 1 };
        let y = consumer.next_i32() * sign;

        consumer.skip(" from ".len());
        let source = consumer.consume_until_char('\n');
        let source_id = get_id(&mut dictionary, &source);

        key_dependencies.push(source_id);

        InstructionKind::AtRelative {
          src: source_id,
          x,
          y
        }
      },
      // Between
      'b' => {
        consumer.skip("etween ".len());
        let from = consumer.consume_until_char(' ');
        let from_key = get_id(&mut dictionary, &from);
        consumer.skip(" and ".len());
        let to = consumer.consume_until_char('\n');
        let to_key = get_id(&mut dictionary, &to);

        key_dependencies.push(from_key);
        key_dependencies.push(to_key);

        InstructionKind::IsBetween { a: from_key, b: to_key}
      }
      // At
      'a' => {
        consumer.skip("t ".len());
        let x = consumer.next_i32();
        consumer.skip(",".len());
        let y = consumer.next_i32();

        InstructionKind::At { x, y }
      },
      _ => panic!("Unrecognized char {}", instruction_char)
    };

    // Skip newline to go to next line
    consumer.skip("\n".len());

    // A repeated key is a constraint: keep the first definition, record the rest
    if instructions.contains_key(&key_id) {
      constraints.push((key_id, instruction_kind));
      continue;
    }

    instructions.insert(key_id, Instruction {
      dependencies: key_dependencies,
      position: (i32::MIN, i32::MIN),
      kind: instruction_kind
    });
  }

  (dictionary, instructions, constraints)
}

fn process_inputs(
  instruction: &mut Instruction,
  instructions: &IdToInstruction,
)
{
  // Check it hasn't been already executed
  assert_eq!(instruction.position.0, i32::MIN);
  assert_eq!(instruction.position.1, i32::MIN);

  match instruction.kind {
    InstructionKind::At {x, y} => {
      instruction.position = (x, y)
    }
    InstructionKind::IsBetween { a, b } => {
      let a_pos = instructions[&a].position;
      let b_pos = instructions[&b].position;

      // Sanity check execution order
      assert_ne!(a_pos.0, i32::MIN);
      assert_ne!(a_pos.1, i32::MIN);
      assert_ne!(b_pos.0, i32::MIN);
      assert_ne!(b_pos.1, i32::MIN);

      let half_pos = ((a_pos.0 + b_pos.0) / 2,  (a_pos.1 + b_pos.1) / 2);
      instruction.position = half_pos;
    }
    InstructionKind::AtRelative { src, x, y } => {
      let src_pos = instructions[&src].position;

      // Sanity check execution order
      assert_ne!(src_pos.0, i32::MIN);
      assert_ne!(src_pos.1, i32::MIN);

      let dest_pos = (src_pos.0 + x, src_pos.1 + y);
      instruction.position = dest_pos;
    }
  }
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> I64tuple {
  let (dictionary, mut instructions, _) = parse_inputs(input);
  // Sanity check
  assert_eq!(dictionary["SHOVEL"], 0);

  let cur_idx = 0;
  let exec_order = topological_sort(&instructions, 0).unwrap();

  for instruction_id in exec_order {
     if let Some(mut instruction) = instructions.remove(&instruction_id) {
      process_inputs(&mut instruction, &instructions);
      instructions.insert(instruction_id, instruction);
    }
  }

  let shovel_val = instructions[&0].position;
  I64tuple(shovel_val.0 as i64, shovel_val.1 as i64)
}

struct GaussianRow {
  coefficients: BTreeMap<u64, f64>,
  rhs: f64
}

impl GaussianRow {
  fn normalize(&mut self, col: u64) {
    let pivot_val = *self.coefficients.get(&col).unwrap();

    for coeff in &mut self.coefficients {
      *coeff.1 /= pivot_val;
    }
    self.rhs /= pivot_val;
  }

  fn eliminate_cols(&mut self, col: u64, pivot_row: &GaussianRow) {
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
  key: u64,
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
    }
  }

  GaussianRow { coefficients, rhs }
}

/// Use gaussian elimination to solve a system of linear equations, this particular version
/// uses sparsity so we don't need to have a like 800x800 matrix and loop over a massive
/// amount of zeros
fn gauss_jordan_sparse_solve(rows : &mut Vec<GaussianRow>, num_cols: usize,  target: u64) -> i64 {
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
      let coeff = *row.coefficients.get(&(col as u64)).unwrap_or(&0f64);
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
      if col as u64 == target {
        panic!("Target variable unsolvable")
      }
      // Ignore variable & skip to next
      continue;
    }

    // Swap pivot row with best row
    rows.swap(pivot_row_idx, best_row_idx as usize);
    // If this is the variable we are targeting, keep track of where it lands
    if col as u64 == target {
      target_row_idx = pivot_row_idx as i32;
    }

    // Normalize the row to the coefficient of the column we are on
    let pivot_row = &mut rows[pivot_row_idx];
    pivot_row.normalize(col as u64);

    // Iterator magic to split around the pivot row to prevent borrow checker issues
    let (above, below_and_pivot) = rows[..num_rows].split_at_mut(pivot_row_idx);
    let (pivot_row, below) = below_and_pivot.split_first_mut().unwrap();
    // Eliminate step to remove column from all other rows
    for row in above.iter_mut().chain(below.iter_mut()) {
      // This can't be the pivot row & is needs to actually have the relevant coefficient
      if !row.coefficients.contains_key(&(col as u64)) {
        continue;
      }

      row.eliminate_cols(col as u64, &pivot_row);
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
        assert_eq!(target, *target_row.coefficients.iter().next().unwrap().0 as u64);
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
  let (dictionary, instructions, constraints) = parse_inputs(input);
  let target = dictionary["X"];
  let num_cols = dictionary.len();

  // We have a vector of index ('dictionary key') to each instruction. This handles that
  // some instructions are defined twice
  let definitions: Vec<(u64, &InstructionKind)> = instructions.iter()
    .map(|(&k, i)| (k, &i.kind))
    .chain(constraints.iter().map(|(k, kind)| (*k, kind)))
    .collect();

  let mut gaussian_rows_x = definitions.iter()
    .map(|&(key, instruction)| make_gaussian_row(key, instruction, 0))
    .collect();

  let mut gaussian_rows_y = definitions.iter()
    .map(|&(key, instruction)| make_gaussian_row(key, instruction, 1))
    .collect();

  let target_x = gauss_jordan_sparse_solve(&mut gaussian_rows_x, num_cols, target);
  let target_y = gauss_jordan_sparse_solve(&mut gaussian_rows_y, num_cols, target);

  I64tuple(target_x, target_y)
}
