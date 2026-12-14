use std::{collections::HashSet, str};

advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let result: u64 = input
        .lines()
        .filter(|line| {
            let mut hash_set = HashSet::new();
            line.split_ascii_whitespace()
                .all(|word| hash_set.insert(word))
        })
        .count() as u64;
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let result: u64 = input
        .lines()
        .filter(|line| {
            let mut hash_set = HashSet::new();
            line
                .split_ascii_whitespace()
                .all(|word| {
                    let mut ordered: Vec<char> = word.chars().collect();
                    ordered.sort_unstable();
                    hash_set.insert(ordered)
            })
        })
        .count() as u64;
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("abcde xyz ecdab");
        assert_eq!(result, Some(0));
    }
}
