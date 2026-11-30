use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
    return utils::ExecDetails {
        day: 11,
        sample: include_bytes!("sample"),
        sample2: None,
        input: include_bytes!("input"),
        task1_function: task1,
        task2_function: task2,
        task1_sample_expected: 3,
        task1_input_expected: -1,
        task2_sample_expected: -1,
        task2_input_expected: -1,
    };
}

fn main() {
    utils::exec(&get_details());
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
    0
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
    0
}