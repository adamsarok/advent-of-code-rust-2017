use std::{collections::{HashMap, HashSet}};

use advent_of_code::line_to_vec_u32;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let mut banks = line_to_vec_u32(input)?;
    let mut seen = HashSet::new();
    while seen.insert(banks.clone()) {
        reallocate(&mut banks);
    }
    Some(seen.len() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut banks = line_to_vec_u32(input)?;
    let mut seen  = HashMap::new();
    let mut i = 0u64;
    loop {
        // if let is shorthand for pattern matching Some(...) and getting the value as "previous"
        if let Some(previous) = seen.insert(banks.clone(), i) {
            return Some(i - previous);
        }
        reallocate(&mut banks);
        i += 1;
    }
}

fn reallocate(banks: &mut [u32]) {
    let (index, &value) = banks
        .iter() //Creates an iterator that yields immutable references to each element in the vector.
        .enumerate() //Wraps the iterator and pairs each element with its zero-based index.
        .rev() //max_by_key returns the last value and we need the first
        .max_by_key(|&(_, v)| v) //max_by_key works with a closure - we use it to compare on value
        .unwrap();
    //extracts the value in Option
    banks[index] = 0;
    let mut alloc_index = index;
    for _ in 0..value {
        alloc_index += 1;
        if alloc_index == index {
            alloc_index += 1;
        }
        if alloc_index >= banks.len() {
            alloc_index = 0;
        }
        banks[alloc_index] += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4));
    }
}
