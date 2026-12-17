advent_of_code::solution!(10);

pub fn part_one(input: &str) -> Option<u64> {
    let mut index = 0usize;
    let len = 256usize;
    let mut numbers: Vec<usize> = (0..len).collect();
    for (skip, command) in input
        .split(',')
        .map(|x| x.parse::<usize>().unwrap())
        .enumerate()
    {
        numbers.rotate_left(index); // rotating shifts all elements in the slice, falling off elements from the end to the beginning
        numbers[..command].reverse();
        numbers.rotate_right(index);

        index = (index + command + skip) % len;
    }
    Some(numbers[0] as u64 * numbers[1] as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut commands: Vec<usize> = input.chars().map(|x| x as u8 as usize).collect();
    commands.extend([17, 31, 73, 47, 23]);
    let mut index = 0usize;
    let mut skip = 0usize;
    let len = 256usize;
    let mut numbers: Vec<usize> = (0..len).collect();
    for _ in 0..64 {
        for command in &commands {
            numbers.rotate_left(index);
            numbers[..*command].reverse();
            numbers.rotate_right(index);

            index = (index + command + skip) % len;
            skip += 1;
        }
    }
    let dense_hash: Vec<usize> = numbers
        .chunks(16)
        .map(|chunk| chunk.iter().fold(0, |acc, &x| acc ^ x))
        .collect();
    let hash: String = dense_hash.iter().map(|n| format!("{n:02x}")).collect();
    println!("{hash}");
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
        let result = part_two("1,2,3");
        assert_eq!(result, None);
    }
}
