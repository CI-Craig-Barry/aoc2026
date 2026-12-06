use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
    return utils::ExecDetails {
        day: 11,
        samples: &[
            utils::Sample { data: include_bytes!("sample"), task1_expected: Some(-1), task2_expected: Some(-1) },
        ],
        input: include_bytes!("input"),
        task1_function: utils::Task::Ref(task1),
        task2_function: utils::Task::Ref(task2),
        task1_input_expected: -1,
        task2_input_expected: -1,
    };
}

#[allow(unused)]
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