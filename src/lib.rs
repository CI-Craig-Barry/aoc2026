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
  use std::ops::{Add, Mul};

  pub struct StringConsumer<'a> {
    /// The unread remainder of the input (borrowed, no copy)
    bytes: &'a [u8],
  }

  impl<'a> StringConsumer<'a> {
    #[inline]
    pub fn from_str(input: &'a str) -> Self {
      Self { bytes: input.as_bytes() }
    }

    #[inline]
    pub fn from_bytes(input: &'a [u8]) -> Self {
      Self { bytes: input }
    }

    #[inline]
    pub fn is_end(&self) -> bool {
      self.bytes.is_empty()
    }

    #[inline]
    pub fn skip(&mut self, amt: usize) {
      // Skipping past the end is allowed (e.g. a trailing newline that isn't there)
      let amt = amt.min(self.bytes.len());
      // SAFETY: amt is clamped to the slice length
      self.bytes = unsafe { self.bytes.get_unchecked(amt..) };
    }

    #[inline]
    
    pub fn skip_until_char(&mut self, ch: char) {
      let n = self.bytes.iter().take_while(|&&b| b != ch as u8).count();
      self.skip(n);
    }

    #[inline]
    pub fn skip_str(&mut self, str: &str) {
      self.skip(str.len());
    }

    /// Consume and return the next byte
    #[inline]
    pub fn next(&mut self) -> u8 {
      let [b, rest @ ..] = self.bytes else { panic!("next() at end of input") };
      self.bytes = rest;
      *b
    }
    
    #[inline]
    pub fn peek(&self) -> u8 {
      self.bytes[0]
    }

    /// Parse an unsigned run of ASCII digits (stops at the first non-digit)
    #[inline(always)]
    fn parse_digits<T: From<u8> + Mul<Output = T> + Add<Output = T> + Copy>(&mut self) -> T {
      let ten = T::from(10);
      let mut result = T::from(0);

      while let [b, rest @ ..] = self.bytes {
        let digit = b.wrapping_sub(b'0');
        if digit > 9 {
          break;
        }
        result = result * ten + T::from(digit);
        self.bytes = rest;
      }

      result
    }

    #[inline]
    pub fn next_u8(&mut self) -> u8 { self.parse_digits() }

    #[inline]
    pub fn next_u16(&mut self) -> u16 { self.parse_digits() }

    #[inline]
    pub fn next_u32(&mut self) -> u32 { self.parse_digits() }

    /// Parses digits only; a leading '-' is not handled
    #[inline]
    pub fn next_i32(&mut self) -> i32 { self.parse_digits() }

    #[inline]
    pub fn next_i64(&mut self) -> i64 { self.parse_digits() }

    #[inline]
    pub fn consume_string(&mut self) -> &'a str {
      let n = self.bytes.iter().take_while(|b| b.is_ascii_alphabetic()).count();
      let (letters, rest) = self.bytes.split_at(n);
      self.bytes = rest;
      // ASCII letters are always valid UTF-8
      std::str::from_utf8(letters).expect("Invalid UTF-8")
    }

    #[inline]
    pub fn consume_until_char(&mut self, stop: u8) -> &'a str {
      std::str::from_utf8(self.consume_bytes_until_char(stop)).expect("Invalid UTF-8")
    }

    /// Consume up to (not including) `stop`, or to the end of input
    #[inline]
    pub fn consume_bytes_until_char(&mut self, stop: u8) -> &'a [u8] {
      let n = self.bytes.iter().position(|&b| b == stop).unwrap_or(self.bytes.len());
      let (head, rest) = self.bytes.split_at(n);
      self.bytes = rest;
      head
    }
  }
}
