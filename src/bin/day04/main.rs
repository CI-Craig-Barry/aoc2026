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

fn check_program(program: &[u8], instructions: &Vec<u8>) -> bool
{
  let mut instructions_copy = instructions.clone();
  let mut instruction_idx = 0;
  let instructions_size = instructions.len();

  for &program_instruction in &program[instructions_size..program.len()] {
    let instruction = instructions_copy[instruction_idx];

    if instruction != program_instruction
    {
      let program_instruction_empty = program_instruction != b'?';
      if program_instruction_empty {
        if instruction != b'?' {
          return false
        }
        else {
          instructions_copy[instruction_idx] = program_instruction;
        }
      }
    }

    instruction_idx += 1;
    instruction_idx %= instructions_size;
  }

  true
}

fn find_shortest_input(program: &[u8]) -> u32
{
  let mut input = Vec::with_capacity(16);

  for &instruction in program {
    input.push(instruction);

    if check_program(&program, &input)
    {
      return input.len() as u32;
    }
  }

  panic!("Failed to solve {:?}", program);
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
  let mut count = 0;

  let mut start_idx = 0;
  for (idx, &byte) in input.iter().enumerate() {
    if byte == b'\n' {
      let program_slice = &input[start_idx..idx];
      count += find_shortest_input(&program_slice);
      start_idx = idx + 1;
    }
  }

  count as i64
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
  let filtered: Vec<u8> = input
    .iter()
    .copied()
    .filter(|&b| b != b'\n')
    .collect();

  let mut cur_program = Vec::with_capacity(2048);

  for instruction in &filtered {
    cur_program.push(*instruction);

    if check_program(&filtered, &cur_program) {
      return cur_program.len() as i64;
    }
  }

  panic!("Failed to solve task 2");
}