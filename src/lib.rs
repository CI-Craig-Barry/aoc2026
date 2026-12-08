pub mod memory;

pub mod utils {

  use colored::Colorize;

  /// Defines the execution structure for a day
  pub struct Sample<'a, T1: std::fmt::Display + std::cmp::PartialEq, T2: std::fmt::Display + std::cmp::PartialEq> {
    pub data: &'a [u8],
    pub task1_expected: Option<T1>,
    pub task2_expected: Option<T2>,
  }

  /// A task function, tagged with whether it needs to mutate its input.
  pub enum Task<T: std::cmp::PartialEq + std::fmt::Display> {
    /// Read-only: receives the original bytes, nothing is copied.
    Ref(fn(&[u8]) -> T),
    /// In-place: receives its own fresh copy of the input on every run.
    Mut(fn(&mut [u8]) -> T),
  }

  // Manual impls: `derive` would wrongly require `T: Copy`, but the
  // variants only hold fn pointers, which are always `Copy`.
  impl<T: std::fmt::Display + std::cmp::PartialEq> Clone for Task<T> {
    fn clone(&self) -> Self { *self }
  }
  impl<T: std::fmt::Display + std::cmp::PartialEq> Copy for Task<T> {}

  impl<T: std::fmt::Display + std::cmp::PartialEq> Task<T> {
    /// Run the task once on `input`, copying only if the task mutates.
    pub fn run(&self, input: &[u8]) -> T {
      match self {
        Task::Ref(f) => f(input),
        Task::Mut(f) => f(&mut input.to_vec()),
      }
    }
  }

  pub struct ExecDetails<'a, T1: std::fmt::Display + std::cmp::PartialEq, T2: std::fmt::Display + std::cmp::PartialEq> {
    pub day: u8,
    pub samples: &'a [Sample<'a, T1, T2>],
    pub input: &'a [u8],
    pub task1_function: Task<T1>,
    pub task2_function: Task<T2>,
    pub task1_input_expected: T1,
    pub task2_input_expected: T2,
  }

  /// Assert the results of a test run match the execution details expected values
  fn assert_result<T: std::cmp::PartialEq + std::fmt::Display>(
    task: &str,
    result: &T,
    expected: &T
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
  pub fn exec<T1: std::fmt::Display + std::cmp::PartialEq,
    T2: std::fmt::Display + std::cmp::PartialEq>
    (details: &ExecDetails<T1, T2>) {
    println!("------ Day: {} ------", details.day);

    let multiple = details.samples.len() > 1;
    let label = |task: u8, idx: usize| {
      if multiple {
        format!("Task {task} Sample {}", idx + 1)
      } else {
        format!("Task {task} Sample")
      }
    };

    // Task 1: samples first, then the real input.
    for (i, sample) in details.samples.iter().enumerate() {
      if let Some(expected) = &sample.task1_expected {
        let result = details.task1_function.run(sample.data);
        assert_result(&label(1, i), &result, expected);
      }
    }
    let result = details.task1_function.run(details.input);
    assert_result("Task 1 Input", &result, &details.task1_input_expected);

    // Task 2: same pattern.
    for (i, sample) in details.samples.iter().enumerate() {
      if let Some(expected) = &sample.task2_expected {
        let result = details.task2_function.run(sample.data);
        assert_result(&label(2, i), &result, expected);
      }
    }
    let result = details.task2_function.run(details.input);
    assert_result("Task 2 Input", &result, &details.task2_input_expected);

    println!();
  }
}

pub mod sample_utils {
  pub struct StringConsumer<'a> {
    /// Borrowed bytes of the input (no copy)
    bytes: &'a [u8],
    /// Store current position in the string
    pos: usize,
    /// Store the size of the bytes
    len: usize,
  }

  impl<'a> StringConsumer<'a> {
    pub fn from_str(input: &'a str) -> Self {
      let bytes = input.as_bytes();

      Self {
        pos: 0,
        len: bytes.len(),
        bytes,
      }
    }

    pub fn from_bytes(input: &'a [u8]) -> Self {
      Self {
        pos: 0,
        len: input.len(),
        bytes: input,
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

    pub fn next_u16(&mut self) -> u16 {
      let mut result = 0u16;

      while self.pos < self.len {
        let b = self.bytes[self.pos];

        if b.is_ascii_digit() {
          // Convert ascii char to actual digit
          let digit = b - b'0';
          result *= 10;
          result += digit as u16;
          self.pos += 1;
        }
        else {
          break;
        }
      }

      result
    }

    pub fn next_u32(&mut self) -> u32 {
      let mut result = 0u32;

      while self.pos < self.len {
        let b = self.bytes[self.pos];

        if b.is_ascii_digit() {
          // Convert ascii char to actual digit
          let digit = b - b'0';
          result *= 10;
          result += digit as u32;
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

    pub fn consume_letters(&mut self) -> &'a str {
      let start_pos = self.pos;

      loop {
        let b = self.bytes[self.pos];

        if !b.is_ascii_alphabetic() || self.pos == self.len - 1 {
          return std::str::from_utf8(&self.bytes[start_pos..self.pos]).expect("Invalid UTF-8");
        }

        self.pos += 1
      }
    }

    pub fn consume_until_char(&mut self, stop_char: char) -> String {
      let start_pos = self.pos;

      while self.pos < self.len {
        let b = self.bytes[self.pos];

        if b as char == stop_char {
          return std::str::from_utf8(&self.bytes[start_pos..self.pos]).expect("Invalid UTF-8").parse().unwrap();
        }

        self.pos += 1
      }

      return std::str::from_utf8(&self.bytes[start_pos..self.pos]).expect("Invalid UTF-8").parse().unwrap();
    }

    pub fn consume_bytes_until_char(&mut self, stop_char: char) -> &'a [u8] {
      let start_pos = self.pos;

      while self.pos < self.len {
        let b = self.bytes[self.pos];

        if b as char == stop_char {
          return &self.bytes[start_pos..self.pos];
        }

        self.pos += 1
      }

      return &self.bytes[start_pos..self.pos];
    }
  }
}