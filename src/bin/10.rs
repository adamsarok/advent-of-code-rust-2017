advent_of_code::solution!(10);

pub fn part_one(input: &str) -> Option<u64> {
    let mut index = 0usize;
    let mut skip = 0usize;
    let len = 256usize;
    let mut numbers: Vec<usize> = (0..len).collect();
    for command in input.split(',').map(|x| x.parse::<usize>().unwrap()) {
        numbers.rotate_left(index); // rotating shifts all elements in the slice, falling off elements from the end to the beginning
        numbers[..command].reverse();
        numbers.rotate_right(index);

        index = (index + command + skip) % len;
        skip += 1;
    }
    Some(numbers[0] as u64 * numbers[1] as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
