use std::cmp::Ordering;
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
fn parse_ids(input: &[u8]) -> [i32; 1000] {
    let mut consumer = StringConsumer::from_bytes(input);

    //Maps ID to its occurrence count
    let mut ids = [0; 1000];

    while !consumer.is_end() {
        let id = consumer.next_i32();
        consumer.skip(1); // Skip newline

        // If doesn't exist, insert 0. Add 1 to result
        ids[id as usize] += 1;
    }

    return ids;
}

/// Find the 3 highest occurence IDs given a sorting function & return the 3 highest multiplied
fn sort_and_find_three_highest_multiplied<F>(ids: [i32; 1000], mut sort_func: F) -> i64
where
    F: FnMut(&i32, &i32) -> Ordering
{
    // The smart way to do this if I wasn't trying to be a try-hard
    // ids.select_nth_unstable_by_key(2, sort_func)

    let mut top = [usize::MAX; 3];
    let mut count = 0;

    for (i, item) in ids.iter().enumerate() {
        // Quick check: if we already have 3 items and the new item isn't greater
        // than the smallest of the top 3 (top[2]), skip immediately. Also skip zeros
        // as they aren't even in the data-set
        if *item == 0 || (count == 3 && sort_func(item, &ids[top[2]]) != Ordering::Greater) {
            continue;
        }

        // Insert into the correct position among the top 3 (sorted descending)
        // Attempt to put in top spot
        if count == 0 || sort_func(item, &ids[top[0]]) == Ordering::Greater {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = i;

        }
        // Attempt to put in 2nd spot
        else if count == 1 || sort_func(item, &ids[top[1]]) == Ordering::Greater {
            top[2] = top[1];
            top[1] = i;
        }
        // Attempt to put in 3rd spot
        else {
            top[2] = i;
        }

        // Increment count as we add to top list
        if count < 3 {
            count += 1;
        }
    }


    let result = top[0] * top[1] * top[2];
    return result as i64
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
    let ids = parse_ids(input);
    // Sort keys ascending
    let sort_func = |a: &i32, b: &i32| a.cmp(&b);

    return sort_and_find_three_highest_multiplied(ids, sort_func);
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
    let ids = parse_ids(input);
    // Sort keys descending
    let sort_func = |a: &i32, b: &i32| b.cmp(&a);

    return sort_and_find_three_highest_multiplied(ids, sort_func);
}
