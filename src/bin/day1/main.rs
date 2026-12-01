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

    //Maps ID to its occurrence count
    let mut ids = [0; 1000];

    ///////////////////////////////////////////////////////////////////
    // Good reasonable implementation that should actually be used
    ///////////////////////////////////////////////////////////////////
    // let mut consumer = StringConsumer::from_bytes(input);
    // while !consumer.is_end() {
    //     let id = consumer.next_i32();
    //     consumer.skip(1); // Skip newline
    //
    //     // If doesn't exist, insert 0. Add 1 to result
    //     ids[id as usize] += 1;
    // }

    ///////////////////////////////////////////////////////////////////
    // Not that, jesus christ
    ///////////////////////////////////////////////////////////////////
    // Check if we are dealing with 2 or 3 character inputs
    let three_chars_idx = input[2] != b'\n';
    const INT_BYTE_LEN: usize = 4;

    let mut idx = 0;

    if three_chars_idx {
        // Iterate 4 bytes at a time to utilize SIMD
        while idx + INT_BYTE_LEN < input.len() {
            // Load the bytes directly into a chunk, this does so in little endian order
            // so bytes will be reversed
            let chunk = u32::from_le_bytes(input[idx..idx + INT_BYTE_LEN].try_into().unwrap());

            // Represents b'0' in each byte pair & b'\n' at the highest byte, subtracting from
            // each chunk converts from ascii to actual digits, so each byte now has the digits with
            // the highest byte containing all zeros to remove the newline
            let digits = chunk - 0x0A30_3030;

            // Disgusting bitwise math to align the digits
            let id = (digits & 0xFF) as usize * 100 +
              ((digits << 16) >> 24) as usize * 10 +
              (digits >> 16) as usize;

            ids[id] += 1;
            idx += 4;
        }
    }
    // 2 character handling, same as above just skipping a byte (required for sample)
    else {
        // Iterate 3 bytes at a time to utilize SIMD
        while idx + 3 < input.len() {
            // Load the bytes directly into a chunk, this does so in little endian order
            // so bytes will be reversed
            let chunk = u32::from_le_bytes(input[idx..idx + 3].try_into().unwrap());

            // Represents b'0' in each byte pair & b'\n' at the highest byte, subtracting from
            // each chunk converts from ascii to actual digits, so each byte now has the digits with
            // the highest byte containing all zeros to remove the newline
            let digits = chunk - 0x000A_3030;

            // Disgusting bitwise math to align the digits
            let id = (digits & 0xFF) as usize * 10 +
              (digits >> 16) as usize * 10;

            ids[id] += 1;
            idx += 3;
        }
    }


    return ids;
}

/// Find the 3 highest occurence IDs given a sorting function & return the 3 highest multiplied
fn sort_and_find_three_highest_multiplied<F>(ids: &[i32; 1000], mut sort_func: F) -> i64
where
    F: FnMut(i32, i32) -> bool
{
    // The smart way to do this if I wasn't trying to be a try-hard
    // ids.select_nth_unstable_by_key(2, sort_func)

    let mut top = [(0i32, 0usize); 3];
    let mut count = 0;

    for (i, &item) in ids.iter().enumerate() {
        if item == 0 {
            continue;
        }

        // Quick check: if we already have 3 items and the new item isn't greater
        // than the smallest of the top 3 (top[2]), skip immediately. Also skip zeros
        // as they aren't even in the data-set
        if count == 3 && !sort_func(item, top[2].0) {
            continue;
        }

        // Insert into the correct position among the top 3 (sorted descending)
        // Attempt to put in top spot
        if count == 0 || sort_func(item, top[0].0) {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = (item, i);

        }
        // Attempt to put in 2nd spot
        else if count == 1 || sort_func(item, top[1].0) {
            top[2] = top[1];
            top[1] = (item, i);
        }
        // Attempt to put in 3rd spot
        else {
            top[2] = (item, i);
        }

        // Increment count as we add to top list
        if count < 3 {
            count += 1;
        }
    }


    let result = top[0].1 * top[1].1 * top[2].1;
    return result as i64
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64 {
    let ids = parse_ids(input);
    // Sort keys ascending
    const SORT_FUNC: fn(i32, i32) -> bool = |a: i32, b: i32| a > b;

    return sort_and_find_three_highest_multiplied(&ids, SORT_FUNC);
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
    let ids = parse_ids(input);
    // Sort keys descending
    const SORT_FUNC: fn(i32, i32) -> bool = |a: i32, b: i32| a < b;

    return sort_and_find_three_highest_multiplied(&ids, SORT_FUNC);
}
