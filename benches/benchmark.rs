extern crate core;

use std::io::IsTerminal;

use std::hint::black_box;

use criterion::{BatchSize, BenchmarkGroup, Criterion};
use criterion::measurement::WallTime;
use aoc2026::memory::{self, Counting};
use aoc2026::utils::{self, Task};

#[global_allocator]
static ALLOC: Counting = Counting;

#[path = "../src/bin/day01/main.rs"]
mod day01;
#[path = "../src/bin/day02/main.rs"]
mod day02;
#[path = "../src/bin/day03/main.rs"]
mod day03;
#[path = "../src/bin/day04/main.rs"]
mod day04;
#[path = "../src/bin/day05/main.rs"]
mod day05;
#[path = "../src/bin/day06/main.rs"]
mod day06;
#[path = "../src/bin/day07/main.rs"]
mod day07;
#[path = "../src/bin/day08/main.rs"]
mod day08;
#[path = "../src/bin/day09/main.rs"]
mod day09;
#[path = "../src/bin/day10/main.rs"]
mod day10;
#[path = "../src/bin/day11/main.rs"]
mod day11;

#[path = "../src/bin/day12/main.rs"]
mod day12;

/// Runs a task once under the counting allocator and prints its heap usage.
/// The input copy is made *outside* the tracked region so it isn't counted.
fn report_memory(day: &str, task: &str, f: Task, input: &[u8]) {
  let (_, usage) = match f {
    Task::Ref(f) => memory::track(|| f(input)),
    Task::Mut(f) => {
      let mut buf = input.to_vec();
      memory::track(|| f(&mut buf))
    }
  };
  println!(
    "{day}/{task}: peak heap {} ({} allocations)",
    format_bytes(usage.peak_bytes),
    usage.allocs
  );
}

fn format_bytes(bytes: usize) -> String {
  match bytes {
    b if b >= 1 << 20 => format!("{:.2} MiB", b as f64 / (1 << 20) as f64),
    b if b >= 1 << 10 => format!("{:.2} KiB", b as f64 / (1 << 10) as f64),
    b => format!("{b} B"),
  }
}

fn benchmark(
  crit: &mut Criterion,
  details: &utils::ExecDetails
) {
  let mut group = crit.benchmark_group(format!("day{:02}", details.day));
  bench_task(&mut group, "task1", details.task1_function, details.input);
  bench_task(&mut group, "task2", details.task2_function, details.input);
}

/// The match on the task kind happens once, outside the timed loop, so each
/// iteration is a plain function-pointer call. Mutating tasks get a fresh copy
/// per iteration, built (and dropped) outside the timed region.
fn bench_task(
  group: &mut BenchmarkGroup<'_, WallTime>,
  name: &str,
  task: Task,
  input: &[u8],
) {
  match task {
    Task::Ref(f) => group.bench_function(name, |b| b.iter(|| f(black_box(input)))),
    Task::Mut(f) => group.bench_function(name, |b| {
      b.iter_batched_ref(|| input.to_vec(), |buf| f(black_box(buf)), BatchSize::SmallInput)
    }),
  };
}

/// Every day the benchmark knows about, in order.
const DAYS: [fn() -> utils::ExecDetails<'static>; 12] = [
  day01::get_details, day02::get_details, day03::get_details, day04::get_details,
  day05::get_details, day06::get_details, day07::get_details, day08::get_details,
  day09::get_details, day10::get_details, day11::get_details, day12::get_details,
];

/// Usage: `cargo bench --bench benchmark -- [DAY...]`, e.g. `-- 3 7`.
/// With no days given, every day is run. Non-numeric arguments (such as the
/// `--bench` flag cargo passes) are ignored.
fn main() {
  let mut days: Vec<usize> = std::env::args()
    .skip(1)
    .filter_map(|arg| arg.parse().ok())
    .collect();

  if days.is_empty() {
    days = (1..=DAYS.len()).collect();
  }

  // We skip criterion's own arg parsing (it would reject the day numbers),
  // so set coloring the way its default `--color auto` would.
  let mut crit = Criterion::default()
    .with_output_color(std::io::stdout().is_terminal());
  let selected: Vec<_> = days
    .into_iter()
    .filter_map(|day| match DAYS.get(day.wrapping_sub(1)) {
      Some(get_details) => Some(get_details()),
      None => {
        eprintln!("No such day: {day} (expected 1-{})", DAYS.len());
        None
      }
    })
    .collect();

  // Memory pass: measured with the counting allocator on.
  for details in &selected {
    let name = format!("day{:02}", details.day);
    report_memory(&name, "task1", details.task1_function, details.input);
    report_memory(&name, "task2", details.task2_function, details.input);
  }
  println!();

  // Timing pass: counting off so it doesn't skew the numbers.
  memory::disable();
  for details in &selected {
    benchmark(&mut crit, details);
  }
  crit.final_summary();
}
