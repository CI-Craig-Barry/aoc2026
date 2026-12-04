pub mod memory;

pub mod utils {

  use colored::Colorize;

  /// Defines the execution structure for a day
  pub struct ExecDetails<'a> {
    pub day: u8,
    pub sample: &'a [u8],
    pub sample2: Option<&'a [u8]>,
    pub input: &'a [u8],
    pub task1_function: fn(input: &[u8]) -> i64,
    pub task2_function: fn(input: &[u8]) -> i64,
    pub task1_sample_expected: i64,
    pub task1_input_expected: i64,
    pub task2_sample_expected: i64,
    pub task2_input_expected: i64,
  }

  /// Assert the results of a test run match the execution details expected values
  fn assert_result(
    task: &str,
    result: i64,
    expected: i64
  )
  {
    if result == expected {
      println!("{} {}", task, "Success".green().bold());
    }
    else {
      println!("{} {} Found {} but expected {}", task, "Failed".red().bold(), result, expected);
    }
  }

  /// Execute a given day & assert the results
  pub fn exec(details: &ExecDetails)
  {
    let mut result: i64;
    println!("------ Day: {} ------", details.day);
    result = (details.task1_function)(&details.sample);
    assert_result("Task 1 Sample", result, details.task1_sample_expected);
    result = (details.task1_function)(&details.input);
    assert_result("Task 1 Input", result, details.task1_input_expected);
    
    if details.sample2.is_some() {
      result = (details.task2_function)(&details.sample2.clone().unwrap());
    }
    else {
      result = (details.task2_function)(&details.sample);
    }
    assert_result("Task 2 Sample", result, details.task2_sample_expected);
    result = (details.task2_function)(&details.input);
    assert_result("Task 2 Input", result, details.task2_input_expected);
    println!();
  }
}

pub mod sample_utils {
  pub struct StringConsumer {
    /// Store's all the bytes of the string
    bytes: Box<[u8]>,
    /// Store current position in the string
    pos: usize,
    /// Store the size of the bytes
    len: usize,
  }

  impl StringConsumer{
    pub fn from_str(input: String) -> Self {
      let bytes = input.into_bytes().into_boxed_slice();

      Self {
        pos: 0,
        len: bytes.len(),
        bytes,
      }
    }

    pub fn from_bytes(input: &[u8]) -> Self {
      Self {
        pos: 0,
        len: input.len(),
        bytes: input.into(),
      }
    }
    
    pub fn is_end(&self) -> bool {
      self.pos >= self.len
    }

    pub fn skip(&mut self, amt: usize) {
      self.pos += amt;
    }

    pub fn skip_str(&mut self, str: &str) {
      self.pos += str.len();
    }

    pub fn next(&mut self) -> char {
      let byte = self.bytes[self.pos];
      self.pos += 1;

      byte as char
    }

    pub fn next_u8(&mut self) -> u8 {
      let mut result = 0;

      while self.pos < self.len {
        let b = self.bytes[self.pos];

        if b.is_ascii_digit() {
          // Convert ascii char to actual digit
          let digit = b - b'0';
          result *= 10;
          result += digit as u8;
          self.pos += 1;
        }
        else {
          break;
        }
      }

      result
    }

    pub fn next_i32(&mut self) -> i32 {
      let mut result = 0;

      while self.pos < self.len {
        let b = self.bytes[self.pos];

        if b.is_ascii_digit() {
          // Convert ascii char to actual digit
          let digit = b - b'0';
          result *= 10;
          result += digit as i32;
          self.pos += 1;
        }
        else {
          break;
        }
      }

      result
    }

    pub fn consume_letters(& mut self) -> &str {
      let start_pos = self.pos;

      loop {
        let b = self.bytes[self.pos];

        if !b.is_ascii_alphabetic() || self.pos == self.len - 1 {
          return std::str::from_utf8(&self.bytes[start_pos..self.pos]).expect("Invalid UTF-8");
        }

        self.pos += 1
      }
    }

    pub fn consume_until_char(&mut self, stop_char: char) -> &str {
      let start_pos = self.pos;

      while self.pos < self.len {
        let b = self.bytes[self.pos];

        if b as char == stop_char {
          return std::str::from_utf8(&self.bytes[start_pos..self.pos]).expect("Invalid UTF-8");
        }

        self.pos += 1
      }

      ""
    }
  }
}