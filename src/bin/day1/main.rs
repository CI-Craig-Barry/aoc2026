use std::cmp::Ordering;
use std::collections::HashMap;
use aoc2026::sample_utils::StringConsumer;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
    return utils::ExecDetails {
        day: 1,
        sample: include_bytes!("sample"),
        sample2: None,
        input: include_bytes!("input"),
        task1_function: task1,
        task2_function: task2,
        task1_sample_expected: 186276,
        task1_input_expected: 100387260,
        task2_sample_expected: 193050,
        task2_input_expected: 259561484,
    };
}

#[allow(unused)]
fn main() {
    utils::exec(&get_details());
}

/// Parse ID from input bytes into map of ID -> occurence count
fn parse_ids(input: &[u8]) -> HashMap<i32, i32> {
    let mut consumer = StringConsumer::from_bytes(input);

    //Maps ID to its occurrence count
    let mut ids: HashMap<i32, i32> = HashMap::with_capacity(input.len() / 4);

    while !consumer.is_end() {
        let id = consumer.next_i32();
        consumer.skip(1); // Skip newline

        // If doesn't exist, insert 0. Add 1 to result
        *ids.entry(id).or_insert(0) += 1;
    }

    return ids;
}

/// Find the 3 highest occurence IDs given a sorting function & return the 3 highest multiplied
fn sort_and_find_three_highest_multiplied<F>(ids: HashMap<i32, i32>, sort_func: F) -> i64
where
    F: FnMut(&(i32, i32), &(i32, i32)) -> Ordering
{
    //Change entries to a list of tuples
    let mut entries: Vec<(i32, i32)> = ids.into_iter().collect();

    //Sort the IDs by their occurrence count, finding the 3 highest given the sort function
    entries.select_nth_unstable_by(2, sort_func);

    let result = entries[0].0 * entries[1].0 * entries[2].0;
    return result as i64
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
    let ids = parse_ids(input);
    // Sort keys ascending
    let sort_func = |a: &(i32, i32), b: &(i32, i32)| b.1.cmp(&a.1);

    return sort_and_find_three_highest_multiplied(ids, sort_func);
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
    let ids = parse_ids(input);
    // Sort keys descending
    let sort_func = |a: &(i32, i32), b: &(i32, i32)| a.1.cmp(&b.1);

    return sort_and_find_three_highest_multiplied(ids, sort_func);
}
