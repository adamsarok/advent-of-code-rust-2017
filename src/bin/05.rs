advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let mut instructions: Vec<isize> = input
        .lines()
        .map(|word| word.trim().parse::<isize>().ok())
        .collect::<Option<_>>()?;
    let mut i: isize = 0;
    let mut result: u64 = 0;
    while i >= 0 && (i as usize) < instructions.len() {
        let index = i as usize;
        let jump = instructions[index];
        instructions[index] += 1;
        i += jump;
        result += 1;
    }
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut instructions: Vec<isize> = input
        .lines()
        .map(|word| word.trim().parse::<isize>().ok())
        .collect::<Option<_>>()?;
    let mut i: isize = 0;
    let mut result: u64 = 0;
    while i >= 0 && (i as usize) < instructions.len() {
        let index = i as usize;
        let jump = instructions[index];
        if jump < 3 {
            instructions[index] += 1;
        } else {
            instructions[index] -= 1;
        }
        i += jump;
        result += 1;
    }
    Some(result)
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
        assert_eq!(result, Some(10));
    }
}
