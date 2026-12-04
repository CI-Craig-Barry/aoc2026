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
    task2_input_expected: -1,
  };
}



fn main() {
  utils::exec(&get_details());
}

fn checkProgram(program: &Vec<u8>, instructions: &Vec<u8>) -> bool
{
  let mut instruction_idx = 0;
  for program_instruction in program {
    let instruction = instructions[instruction_idx];

    if(*program_instruction != 0 && instruction != 0 && instruction != *program_instruction)
    {
      return false
    }

    instruction_idx += 1;
    instruction_idx %= instructions.len()
  }

  return true
}

const ALL_INSTRUCTIONS: [u8; 6] = [1, 2, 3, 4, 5, 6];

fn makeInputRecurs(program: Vec<u8>, max_len: u8, programs: &mut Vec<Vec<u8>>)
{
  if(program.len() >= max_len as usize)
  {
    programs.push(program)
  }
  else
  {
    for x in ALL_INSTRUCTIONS {
      let mut program_clone = program.clone();
      program_clone.push(x);
      makeInputRecurs(program_clone, max_len, programs);
    }
  }
}

fn findShortestInput(program: &Vec<u8>) -> u32
{
  for programLen in 1..=program.len() {
    let mut programs: Vec<Vec<u8>> = vec![];
    makeInputRecurs(vec![], programLen as u8, &mut programs);

    for p in programs {
      if(checkProgram(&program, &p)) {
        return programLen as u32;
      }
    }

  }

  return u32::MAX;
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
  // let mut count = 0;
  //
  // let mut program = vec![];
  //
  // for &b in input {
  //   match b {
  //     b'r' => program.push(1),
  //     b'o' => program.push(2),
  //     b'y' => program.push(3),
  //     b'g' => program.push(4),
  //     b'b' => program.push(5),
  //     b'v' => program.push(6),
  //     b'?' => program.push(0),
  //     b'\n' => {
  //       count += findShortestInput(&program);
  //       program = vec![];
  //     }
  //     _ => panic!("Bad input {}", b),
  //   };
  // }
  //
  // count as i64

  0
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

  let mut check_program = vec![];

  for (idx, &instruction) in program.iter().enumerate() {
    check_program.push(instruction);

    let valid_program = check_program.iter().any(|x| *x != 0);

    if valid_program && checkProgram(&program, &check_program) {
      return idx as i64 + 1
    }
  }

  -999
}