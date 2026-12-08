use aoc2026::sample_utils::StringConsumer;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a, String, String> {
    return utils::ExecDetails {
        day: 8,
        samples: vec![utils::Sample {
            data: include_bytes!("sample"),
            task1_expected: Some("dceacbed".to_string()),
            task2_expected: Some("edebcaac".to_string()),
        }]
        .leak(),
        input: include_bytes!("input"),
        task1_function: utils::Task::Ref(task1),
        task2_function: utils::Task::Ref(task2),
        task1_input_expected: "hnnrsmtrnbhrpsmh".to_string(),
        task2_input_expected: "shmtrnbpprhmtbps".to_string(),
    };
}

#[allow(unused)]
fn main() {
    utils::exec(&get_details());
}

struct PasswordProperties<'a> {
    seed: &'a [u8],
    start: u16,
    len: u16,
}

fn parse_password_properties(input: &[u8]) -> PasswordProperties<'_> {
    let mut consumer = StringConsumer::from_bytes(input);
    consumer.skip("Seed: ".len());
    let seed = consumer.consume_bytes_until_char(b'\n');
    consumer.skip("\nPassword start: ".len());
    let start = consumer.next_u16();
    consumer.skip("\nPassword length: ".len());
    let len = consumer.next_u16();

    PasswordProperties { seed, start, len }
}

fn get_step_and_idx(n: u64, start_len: u64) -> (u64, u64) {
    // Repeated addition formula is x = (n(n+1) / 2)
    // Turns into quadratic n^2 + n - 2x = 0
    // Solves to n = -1 + sqrt(1 + 8x) / 2
    // If we add a starting value a then we can solve as
    // n = -1 + sqrt(1 + 8(x - a)) / 2
    // We run into a problem with the sqrt however when dealing with integers, so we
    // need to do the equation as floats then round the sqrt up & round the up

    // Using floats and rounding:
    // let isqrt_ceil = |n: i64| (n-1).isqrt() + 1;
    // let num_steps = ((-1f64 + isqrt_ceil(1 + 8 * (n - start_len) as i64) as f64) / 2f64).ceil() as u64;

    // Faster integer-only math (basically just some hacks to make rounding down always work):
    let num_steps = ((-1i64 + (8 * (n - start_len) - 7).isqrt() as i64) / 2 + 1) as u64;
    let cur_len = start_len + ((num_steps * (num_steps + 1)) / 2);
    let idx = cur_len - n;

    (num_steps, idx)
}

fn get_initial_idx(n : u64, start_len: u64) -> u64 {
    let mut x = n;

    while x > start_len {
        let (num_steps, idx) = get_step_and_idx(x, start_len);
        x = num_steps + idx;
    }

    // Minus so it aligns with 0-based indices
    x - 1
}

fn solve(input: &[u8], start_offset: u64) -> String {
    // Calculate which step it is at and at which point in the step
    let properties = parse_password_properties(input);

    let mut password = String::with_capacity(properties.len as usize);
    let seed_len = properties.seed .len() as u64;
    let start_idx = properties.start as u64 + start_offset;
    let end_idx = start_idx + properties.len as u64;

    for i in start_idx..end_idx {
        let idx = get_initial_idx(i, seed_len);
        password.push(properties.seed[idx as usize] as char);
    }

    password
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> String {
    solve(input, 0)
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> String {
    solve(input, 100_000_000_000_000u64)
}
