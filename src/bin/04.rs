use std::{collections::HashSet, str};

advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let mut result: u64 = 0;
    for line in input.lines() {
        let mut hash_set = HashSet::new();
        let mut valid = true;
        for word in line.split_whitespace() {
            if hash_set.contains(word) {
                valid = false;
                break;
            }
            hash_set.insert(word);
        }
        if valid {
            result += 1;
        }
    }
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut result: u64 = 0;
    for line in input.lines() {
        let mut hash_set = HashSet::new();
        let mut valid = true;
        for word in line.split_whitespace() {
            let mut ordered: Vec<char> = word.chars().into_iter().collect();
            ordered.sort();
            let ordered_str = String::from_iter(ordered);
            if hash_set.contains(&ordered_str) {
                valid = false;
                break;
            }
            hash_set.insert(ordered_str);
        }
        if valid {
            result += 1;
        }
    }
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
