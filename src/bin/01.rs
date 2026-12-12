advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    compare_digit(input, 1)
}

pub fn part_two(input: &str) -> Option<u64> {
    compare_digit(input, input.trim().len()/2)
}

fn compare_digit(input: &str, skip: usize) -> Option<u64> {
    let digits: Vec<u32> = input
        .trim()
        .chars()
        .filter_map(|ch| ch.to_digit(10))
        .collect();  //|ch| is closure, equivalent to a lambda in C#
    let successors = digits
        .iter()
        .cycle()
        .skip(skip);
    let mut result = 0;
    //zip: zips up two iterators into a single iterator of pairs
    for (&digit, &next) in digits
        .iter()
        .zip(successors) {
        if digit == next {
            result += u64::from(digit);
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one("91212129");
        assert_eq!(result, Some(9));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }
}
