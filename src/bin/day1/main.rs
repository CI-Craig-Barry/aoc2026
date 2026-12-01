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
    let mut ids: HashMap<i32, i32> = HashMap::new();

    loop {
        if consumer.is_end()
        {
            break;
        }

        let id = consumer.next_i32();
        consumer.skip(1); // Skip newline

        // If doesn't exist, insert 0. Add 1 to result
        *ids.entry(id).or_insert(0) += 1;
    }

    return ids;
}

/// Find the 3 highest occurence IDs given a sorting function & return the 3 highest multiplied
fn sort_and_find_three_highest_multiplied<F>(ids: &HashMap<i32, i32>, sort_func: F) -> i64
where
    F: FnMut(&&i32, &&i32) -> Ordering
{
    //Retrieve the unique ID values
    let mut id_keys: Vec<_> = ids.keys().collect();

    //Sort the IDs by their occurence count, finding the 3 highest given the sort function
    id_keys.select_nth_unstable_by(2, sort_func);

    let result = *id_keys[0] * *id_keys[1] * *id_keys[2];
    return result as i64
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
    let ids = parse_ids(input);
    // Sort keys ascending
    let sort_func = |a_key: &&i32, b_key: &&i32| ids[b_key].cmp(&ids[a_key]);

    return sort_and_find_three_highest_multiplied(&ids, sort_func);
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
    let ids = parse_ids(input);
    // Sort keys descending
    let sort_func = |a_key: &&i32, b_key: &&i32| ids[a_key].cmp(&ids[b_key]);

    return sort_and_find_three_highest_multiplied(&ids, sort_func);
}
