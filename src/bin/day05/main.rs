use std::collections::VecDeque;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
  return utils::ExecDetails {
    day: 5,
    samples: &[
      utils::Sample { data: include_bytes!("sample"), task1_expected: Some(4268), task2_expected: Some(35332647) },
    ],
    input: include_bytes!("input"),
    task1_function: utils::Task::Ref(task1),
    task2_function: utils::Task::Ref(task2),
    task1_input_expected: 29137,
    task2_input_expected: 39690633,
  };
}

#[allow(unused)]
fn main() {
  utils::exec(&get_details());
}

enum Button {
  NUMBER {num: u8},
  MULTIPLY {num: u8},
  DIVIDE {num: u8},
  REPLACE {a: u8, b:u8},
  OCTAL,
  BACKSPACE,
}

fn parse_inputs(input: &[u8]) -> Vec<Button> {
  let mut buttons = Vec::with_capacity(10);
  let input_len = input.len();
  let mut idx = 1;
  while idx < input_len {
    let byte = &input[idx];

    let button: Button;

    match byte {
      b'/' => {
        button = Button::DIVIDE {
          num: input[idx + 1] - b'0'
        };
        // Put fast instructions at start of loop
        buttons.insert(0, button);
        idx += 5;
      },
      b'*' => {
        button = Button::MULTIPLY {
          num: input[idx + 1] - b'0'
        };
        buttons.insert(0, button);
        idx += 5;
      }
      b'o' => {
        button = Button::OCTAL;
        idx += 6;
        buttons.push(button);
      },
      b'b' => {
        button = Button::BACKSPACE;
        buttons.insert(0, button);
        idx += 7;
      },
      // Hit this point its either digit or replace
      _ => {
        let num1 = input[idx] - b'0';

        if input[idx + 1] == b']' {
          button = Button::NUMBER {
            num: num1
          };
          buttons.insert(0, button);
          idx += 4;
        } else {
            button = Button::REPLACE {
            a: num1,
            b: input[idx + 3] - b'0'
          };
          buttons.push(button);
          idx += 7;
        }
      }
    }
  }

  buttons
}

fn push_button(cur_number: u32, button: &Button) -> u32
{
  match button {
    Button::NUMBER { num } => {
      (cur_number * 10) + *num as u32
    }
    Button::MULTIPLY { num } => {
      cur_number * *num as u32
    }
    Button::DIVIDE { num } => {
      cur_number / *num as u32
    }
    Button::REPLACE { a, b } => {
      let num_1 = *a as u32;
      let num_2 = *b as u32;
      let mut result = 0u32;
      let mut multiplier = 1u32;
      let mut input = cur_number;

      loop {
        let digit = input % 10;
        let replacement = if digit == num_1 { num_2 } else { digit };
        result += replacement * multiplier;

        input /= 10;
        if input == 0 {
          break;
        }
        multiplier *= 10;
      }
      result
    }
    Button::OCTAL => {
      let mut octal = 0;
      let mut place = 1u32;
      let mut result = cur_number;
      while result > 0 {
        octal += (result & 7) * place; //mod 8 * digit place (right to left)
        result >>= 3; //Divide by 8
        place *= 10;
      }
      octal
    }
    Button::BACKSPACE => {
      cur_number / 10
    }
  }
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
  let buttons = parse_inputs(input);

  let mut result = 0i64;

  let mut unchecked = VecDeque::with_capacity(512);
  unchecked.push_back(0);

  let mut discovered = vec![u8::MAX; 1_000];
  discovered[0] = 0;

  while let Some(next) = unchecked.pop_front() {
    let next_discovery = discovered[next as usize] + 1;

    for button in &buttons {
      let new_result = push_button(next, button);

      // If this value has not been seen before
      if discovered[new_result as usize] == u8::MAX {
        discovered[new_result as usize] = next_discovery;
        result += new_result as i64;

        // Up to 3 steps, no reason to continue from this point as that's
        // the problem boundary
        if next_discovery < 3 {
          // Push_back so we search in BFS order (i.e. we find all 2step discoverys
          // before we find any 3 step discoverys, so we don't need to do any kind of
          // sorting)
          unchecked.push_back(new_result);
        }
      }
    }
  }

  result
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
  let buttons = parse_inputs(input);

  let mut result = 0i64;
  let mut discovered = vec![false; 10_000];
  discovered[0] = true;

  let mut unchecked = VecDeque::with_capacity(4_096);
  unchecked.push_front(0);

  while let Some(next) = unchecked.pop_front() {
    for button in &buttons {
      let new_result = push_button(next, button);

      if new_result < 10_000 && !discovered[new_result as usize]
      {
        discovered[new_result as usize] = true;
        unchecked.push_front(new_result);
        result += new_result as i64;
      }
    }
  }

  result
}