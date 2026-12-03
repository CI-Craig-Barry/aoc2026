use std::arch::x86_64::*;
use std::cmp::min;
use std::mem::forget;
use std::time::Instant;
use aoc2026::utils;

pub fn get_details<'a>() -> utils::ExecDetails<'a> {
    return utils::ExecDetails {
        day: 3,
        sample: include_bytes!("sample"),
        sample2: None,
        input: include_bytes!("input"),
        task1_function: task1,
        task2_function: task2,
        task1_sample_expected: 91,
        task1_input_expected: 275,
        task2_sample_expected: 196,
        task2_input_expected: 906,
    };
}

fn main() {
    utils::exec(&get_details());
}

struct Grid
{
    width: usize,
    height: usize,
    trees: Vec<bool>,
    tree_idxs: Vec<usize>,
}

impl Grid
{
    fn idx_to_coord(&self, idx: usize) -> (i32, i32)
    {
        (
            (idx % self.width) as i32,
            (idx / self.height) as i32
        )
    }

    fn coord_to_idx(&self, coord: (i32, i32)) -> usize
    {
        (coord.0 as usize + (coord.1 as usize * self.width))
    }

    fn is_real_pos(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32
    }

    fn has_tree(&self, x_pos: i32, y_pos: i32) -> bool
    {
        // No bounds checking
        let idx = self.coord_to_idx((x_pos, y_pos));
        return self.trees[idx];

        // With bounds checking
        // if(self.is_real_pos(x_pos, y_pos))
        // {
        //   let idx = self.coord_to_idx((x_pos, y_pos));
        //   return self.trees[idx];
        // }

        // false
    }
}

fn is_unrotated_square(grid: &Grid, x_pos: i32, y_pos: i32, size: usize) -> bool
{
    // let tr = (x_pos + size as i32, y_pos);
    // if(!grid.has_tree(tr.0, tr.1))
    // {
    //   return false;
    // }

    let br = (x_pos + size as i32, y_pos + size as i32);
    if (!grid.has_tree(br.0, br.1))
    {
        return false;
    }

    let bl = (x_pos, y_pos + size as i32);
    grid.has_tree(bl.0, bl.1)
}

// Given the top 2 indexes of a square (assumed trees & within the grid). Does this
// form a square on the grid (no validation done that bottom points are within the
// grid, must be managed by the caller
fn is_unrotated_square_given_top_idxs(grid: &Grid, idx1: usize, idx2: usize) -> bool
{
    assert!(idx1 < idx2);

    let size = idx2 - idx1;

    let br_idx = idx2 + (grid.width * size);
    if (!grid.trees[br_idx])
    {
        return false;
    }

    let bl_idx = idx1 + (grid.width * size);;
    grid.trees[bl_idx]
}

fn find_num_squares_from_tl_point(grid: &Grid, x_pos: i32, y_pos: i32) -> usize
{
    let mut count = 0;
    let possible_squares = min(grid.width - x_pos as usize - 1,
                               grid.height - y_pos as usize - 1);

    for size in 1i32..=possible_squares as i32
    {
        let tr = (x_pos + size, y_pos);
        if (!grid.has_tree(tr.0, tr.1))
        {
            continue;
        }
        let br = (x_pos + size, y_pos + size);
        if (!grid.has_tree(br.0, br.1))
        {
            continue;
        }
        let bl = (x_pos, y_pos + size);
        if (grid.has_tree(bl.0, bl.1))
        {
            count += 1;
        }
    }

    count
}

fn find_num_squares_from_tl_point_2(grid: &Grid, x_pos: i32, y_pos: i32) -> usize
{
    let mut count = 0;
    let possible_squares = (grid.width - x_pos as usize - 1) +
        (grid.height - y_pos as usize - 1);

    for size in 1i32..=possible_squares as i32
    {
        let num_tr_positions = size;
        let mut vec_to_tr = (size, 0);

        // For each possible top right position
        for _ in 0..num_tr_positions {
            let tr = (x_pos + vec_to_tr.0, y_pos + vec_to_tr.1);
            if (!grid.has_tree(tr.0, tr.1))
            {
                // Move diagonally towards bl of grid
                vec_to_tr = (vec_to_tr.0 - 1, vec_to_tr.1 + 1);
                continue;
            }
            let br = (tr.0 - vec_to_tr.1, tr.1 + vec_to_tr.0);
            if (!grid.has_tree(br.0, br.1))
            {
                // Move diagonally towards bl of grid
                vec_to_tr = (vec_to_tr.0 - 1, vec_to_tr.1 + 1);
                continue;
            }
            let bl = (x_pos - vec_to_tr.1, y_pos + vec_to_tr.0);
            if (grid.has_tree(bl.0, bl.1))
            {
                count += 1;
            }

            // Move diagonally towards bl of grid
            vec_to_tr = (vec_to_tr.0 - 1, vec_to_tr.1 + 1);
        }
    }

    count
}

fn parse_scalar(input: &[u8], width: usize, height: usize, stride: usize) -> Vec<Bits_256> {
    let mut rows = Vec::with_capacity(height);
    for r in 0..height {
        let row_slice = &input[r * stride..r * stride + width];
        let mut bits = [0u64; 4];
        for (col, &b) in row_slice.iter().enumerate() {
            if b == b'#' {
                bits[col >> 6] |= 1u64 << (col & 63);
            }
        }
        rows.push(Bits_256(bits));
    }

    rows
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn handle_avx2(
    input: &[u8],
    width: usize,
    height: usize,
) -> Vec<Bits_256> {
    let mut rows = Vec::with_capacity(height);
    const AVX_BYTE_SIZE: usize = 32;

    // Copies a u8 into all 32 registers, this is just 32 consecutive hashes
    let hash_mask = _mm256_set1_epi8(b'#' as i8);

    // Full line in the input is the width of the grid + newline character
    let line_width = width + 1;

    for row_idx in 0..height {
        // Get pointer to start of the row
        let row_ptr = input.as_ptr().offset((row_idx * line_width) as isize);
        let mut bits = [0u64; 4];

        let mut col = 0;
        //Process chunks of 32 bytes at a time
        while col + AVX_BYTE_SIZE <= width {
            // Put the chunk to process in a register
            let chunk = _mm256_loadu_si256(row_ptr.add(col) as *const __m256i);
            // Compares eah byte individually to check for equallity with the hask mask
            let equality_mask_dense = _mm256_cmpeq_epi8(chunk, hash_mask);
            // Takes the most significant bit of each byte & combines them
            // (essentially condenser the above mask to one integer we can process easier)
            // Note we convert to u32 first as converting straight to u64 would mean the bit pattern
            // is totally lost if its a negative number (as it will overflow as a u64 rather than
            // as a u32 leading to entirely different bits)
            let equality_mask = _mm256_movemask_epi8(equality_mask_dense) as u32 as u64;

            // Every 2 chunks fills 1 bit, This is equivalent to dividing the column number by 32
            let bits_idx = col >> 6;
            // 7 bottom bytes of offset will either give us 32 or 0 depending on whether its an
            // even or odd iterator, that is also the amount we offset the
            let offset = col & 63; // Gets the bottom
            // Place the next 8 bits in the next part of the bits
            bits[bits_idx] |= equality_mask << offset;

            col += 32;
        }

        // Handle remaining bytes, definitely a better way to do this but we'll
        // see if it makes a difference first
        while col < width {
            if *row_ptr.add(col) == b'#' {
                bits[col >> 6] |= 1u64 << (col & 63);
            }
            col += 1;
        }

        rows.push(Bits_256(bits));
    }

    rows
}

//
// #[derive(Copy, Clone, Default)]
#[derive(PartialEq)]
struct Bits_256([u64; 4]);

impl Bits_256 {
    #[inline(always)]
    pub fn and(&self, other: &Self) -> Self {
        Bits_256([
            self.0[0] & other.0[0],
            self.0[1] & other.0[1],
            self.0[2] & other.0[2],
            self.0[3] & other.0[3],
        ])
    }

    #[inline(always)]
    fn count_ones(self) -> u32 {
        self.0[0].count_ones() +
            self.0[1].count_ones() +
            self.0[2].count_ones() +
            self.0[3].count_ones()
    }

    #[inline(always)]
    pub fn right_shift(&self, shift: usize) -> Self {
        let word_shift = shift >> 6; // shift / 64
        let bit_shift = shift & 63;  // shift % 64

        let mut out = [0u64; 4];

        if bit_shift != 0 {
            let inv_shift = 64 - bit_shift;

            // Iterate over only the words that are actually affected
            for i in 0..(4 - word_shift) {
                // Do the normal right shift on the relevant word
                out[i] = self.0[i + word_shift] >> bit_shift;

                // Calculate overflow into the next word
                if i + word_shift + 1 < 4 {
                    out[i] |= self.0[i + word_shift + 1] << inv_shift;
                }
            }
        }
        //If its a factor of 64, just move bytes
        else {
            for i in 0..(4 - word_shift) {
                out[i] = self.0[i + word_shift];
            }
        }

        Bits_256(out)
    }
}

#[allow(unused_variables)]
pub fn task1(input: &[u8]) -> i64
{
    let width = input.iter().position(|&b| b == b'\n').unwrap();
    let height = input.len() / (width + 1);

    let s1 = Instant::now();
    let rows: Vec<Bits_256>;
    unsafe {
        rows = handle_avx2(input, width, height);
    }

    let t1 = s1.elapsed();
    let s2 = Instant::now();
    // Count unrotated squares using bit-parallelism
    let mut count: u32 = 0;
    let abs_max_square_size = min(width, height);

    for row_idx in 0..(height -1) {
        let top_row = &rows[row_idx];
        let max_size = min(height - 1 - row_idx, abs_max_square_size - 1);

        // Check all possible square side lengths `d` simultaneously across the entire row
        for sub_row_idx in 1..=max_size {
            let bot_row = &rows[row_idx + sub_row_idx];
            // Get the square that are common to both
            let common = top_row.and(&bot_row);
            let common_shift = &common.right_shift(sub_row_idx);
            let squares = common.and(common_shift);
            count += squares.count_ones();
        }
    }

    let t2 = s2.elapsed();
    println!("Task 1: {:?} + {:?}", s1.elapsed(), s2.elapsed());

    count as i64

    // let mut grid = Grid {
    //   width: 0,
    //   height: 1,
    //   trees: Vec::with_capacity(input.len()),
    //   tree_idxs: Vec::with_capacity(input.len())
    // };
    //
    // let mut idx = 0;
    // //Parse grid
    // for &b in input {
    //   if b == b'#' {
    //     grid.tree_idxs.push(idx);
    //     grid.trees.push(true);
    //     idx += 1;
    //   } else if b == b'.' {
    //     grid.trees.push(false);
    //     idx += 1;
    //   } else if b == b'\n' {
    //     // Get grid width
    //     if grid.width == 0 {
    //       grid.width = idx;
    //     }
    //
    //     grid.height += 1;
    //   }
    // }
    //
    // let mut count = 0;
    // //Iterate each square with a tree on it
    // for (i, &root_idx) in grid.tree_idxs.iter().enumerate() {
    //   // let end_of_row_idx = ((root_idx / grid.width) + 1) * grid.width ;
    //   // The end of row given the max square size
    //   let grid_pos = grid.idx_to_coord(root_idx);
    //   let max_size = min(grid.width - grid_pos.0 as usize, grid.height - grid_pos.1 as usize);
    //   let end_max_square_idx = root_idx + max_size;
    //
    //   //Iterate each other square with a tree on it until we hit the next row
    //   for &next_idx in grid.tree_idxs.iter().skip(i + 1) {
    //     if(next_idx >= end_max_square_idx) {
    //       break;
    //     }
    //
    //     if is_unrotated_square_given_top_idxs(&grid, root_idx, next_idx) {
    //       count += 1;
    //     }
    //   }
    // };
    //
    // count
}

#[allow(unused_variables)]
pub fn task2(input: &[u8]) -> i64 {
    let mut grid = Grid {
        width: 0,
        height: 1,
        trees: Vec::with_capacity(input.len()),
        tree_idxs: Vec::with_capacity(input.len()),
    };

    //Parse grid
    for (idx, &b) in input.iter().enumerate() {
        match b {
            b'.' => grid.trees.push(false),
            b'#' => grid.trees.push(true),
            b'\n' => {
                // Get grid width
                if grid.width == 0 {
                    grid.width = idx;
                }

                grid.height += 1;
            }
            _ => panic!("Unknown char: {}", b)
        }
    }

    let mut count = 0i64;
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.has_tree(x as i32, y as i32) {
                count += find_num_squares_from_tl_point_2(&grid, x as i32, y as i32) as i64;
            }
        }
    }

    count
}