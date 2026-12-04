use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
  return utils::ExecDetails {
    day: 4,
    sample: include_bytes!("sample"),
    sample2: Some(include_bytes!("sample2")),
    input: include_bytes!("input"),
    task1_function: task1,
    task2_function: task2,
    task1_sample_expected: 16,
    task1_input_expected: 7964,
    task2_sample_expected: 16,
    task2_input_expected: 1579,
  };
}



fn main() {
  utils::exec(&get_details());
}

fn check_program(program: &Vec<u8>, instructions: &Vec<u8>) -> bool
{
  let mut instructions_copy = instructions.clone();
  let mut instruction_idx = 0;
  for program_instruction in program {
    let instruction = instructions_copy[instruction_idx];

    if instruction != *program_instruction
    {
      if *program_instruction != 0 && instruction != 0 {
        return false
      }
      // If I sent a zero, but the program expects a zero. We learn nothing
      // If I sent a value, but the program expects a zero. We learn nothing
      // If I sent a zero, but program expects as value. That value is assigned from here on out
      else if instruction == 0 && *program_instruction != 0 {
        instructions_copy[instruction_idx] = program_instruction.clone();
      }
    }

    instruction_idx += 1;
    instruction_idx %= instructions_copy.len()
  }

  true
}

fn find_shortest_input(program: &Vec<u8>) -> u32
{
  let mut input = vec![];

  for instruction_idx in 0..program.len() {
    let instruction = program[instruction_idx];
    input.push(instruction);

    if check_program(&program, &input)
    {
      return instruction_idx as u32 + 1;
    }
  }

  panic!("Failed to solve {:?}", program);
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
  let mut count = 0;

  let mut program = vec![];

  for &b in input {
    match b {
      b'r' => program.push(1),
      b'o' => program.push(2),
      b'y' => program.push(3),
      b'g' => program.push(4),
      b'b' => program.push(5),
      b'v' => program.push(6),
      b'?' => program.push(0),
      b'\n' => {
        count += find_shortest_input(&program);
        program = vec![];
      }
      _ => panic!("Bad input {}", b),
    };
  }

  count as i64
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
  let mut program = vec![];

  for &b in input {
    match b {
      b'r' => program.push(1),
      b'o' => program.push(2),
      b'y' => program.push(3),
      b'g' => program.push(4),
      b'b' => program.push(5),
      b'v' => program.push(6),
      b'?' => program.push(0),
      b'\n' => {}
      _ => panic!("Bad input {}", b),
    };
  }

  let mut cur_program = vec![];

  for (idx, &instruction) in program.iter().enumerate() {
    cur_program.push(instruction);

    if check_program(&program, &cur_program) {
      return idx as i64 + 1
    }
  }

  -999
}