use std::collections::VecDeque;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
  return utils::ExecDetails {
    day: 5,
    sample: include_bytes!("sample"),
    sample2: None,
    input: include_bytes!("input"),
    task1_function: task1,
    task2_function: task2,
    task1_sample_expected: 4268,
    task1_input_expected: 29137,
    task2_sample_expected: 35332647,
    task2_input_expected: 39690633,
  };
}

fn main() {
  utils::exec(&get_details());
}

#[derive(Debug)]
#[derive(PartialEq)]
#[derive(Clone)]
enum ButtonType {
  NUMBER = 0,
  MULTIPLY = 1,
  DIVIDE = 2,
  REPLACE = 3,
  OCTAL = 4,
  BACKSPACE = 5,
}
#[derive(Debug)]
#[derive(Clone)]
struct Button {
  button_type: ButtonType,
  number1: Option<u8>,
  number2: Option<u8>
}

fn parse_inputs(input: &[u8]) -> Vec<Button> {
  let mut buttons = Vec::with_capacity(10);
  let input_len = input.len();
  let mut idx = 1;
  while idx < input_len {
    let byte = &input[idx];

    let mut button = Button {
      button_type: ButtonType::BACKSPACE,
      number2: None,
      number1: None
    };

    match byte {
      b'/' => {
        button.button_type = ButtonType::DIVIDE;
        button.number1 = Some(input[idx + 1] - b'0');
        idx += 5
      },
      b'*' => {
        button.button_type = ButtonType::MULTIPLY;
        button.number1 = Some(input[idx + 1] - b'0');
        idx += 5;
      }
      b'o' => {
        button.button_type = ButtonType::OCTAL;
        idx += 6
      },
      b'b' => {
        button.button_type = ButtonType::BACKSPACE;
        idx += 7
      },
      // Hit this point its either digit or replace
      _ => {
        button.number1 = Some(input[idx] - b'0');

        if input[idx + 1] == b']' {
          button.button_type = ButtonType::NUMBER;
          idx += 4
        } else {
          button.button_type = ButtonType::REPLACE;
          button.number2 = Some(input[idx + 3] - b'0');
          idx += 7
        }
      }
    }

    buttons.push(button);
  }

  buttons
}

fn push_button(cur_number: u32, button: &Button) -> u32
{
  match button.button_type {
    ButtonType::NUMBER => {
      (cur_number * 10) + button.number1.unwrap() as u32
    }
    ButtonType::MULTIPLY => {
      cur_number * button.number1.unwrap() as u32
    }
    ButtonType::DIVIDE => {
      cur_number / button.number1.unwrap() as u32
    }
    ButtonType::REPLACE => {
      let num_1 = button.number1.unwrap() as u32;
      let num_2 = button.number2.unwrap() as u32;

      if cur_number != 0 {
        let mut result = 0u32;
        let mut multiplier = 1u32;
        let mut input = cur_number;

        while input > 0 {
          let digit = input % 10;
          let replacement = if digit == num_1 {num_2} else {digit};

          result += replacement * multiplier;
          multiplier = multiplier * 10;
          input /= 10
        }
        result
      }
      else {
        if num_1 == 0 { num_2 as u32 } else { 0 }
      }
    }
    ButtonType::OCTAL => {
      let mut octal = 0;
      let mut place = 1u32;
      let mut _result = cur_number;
      while _result > 0 {
        octal += (_result % 8) * place; //mod 8 * digit place (right to left)
        _result /= 8; //Divide by 8
        place *= 10;
      }
      octal
    }
    ButtonType::BACKSPACE => {
      cur_number / 10
    }
  }
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
  let buttons = parse_inputs(input);

  let mut result = 0i64;
  let mut discovered = vec![false; 1_000];

  // Supper basic brute force
  for i in 0..buttons.len() {
    // if buttons[i].button_type == ButtonType::NUMBER {
      let r1 = push_button(0, &buttons[i]);
      if !discovered[r1 as usize] {
        discovered[r1 as usize] = true;
        result += r1 as i64;
      };

      for j in 0..buttons.len() {
        let r2 = push_button(r1, &buttons[j]);
        if !discovered[r2 as usize] {
          discovered[r2 as usize] = true;
          result += r2 as i64;
        };

        for k in 0..buttons.len() {
          let r3 = push_button(r2, &buttons[k]);
          if !discovered[r3 as usize] {
            discovered[r3 as usize] = true;
            result += r3 as i64;
          };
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

  while !unchecked.is_empty() {
    let next = unchecked.pop_front().unwrap();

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