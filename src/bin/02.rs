advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let mut result: u64 = 0;
    for line in input.lines() {
        let row: Vec<u32> = line
            .split_whitespace()
            .map(|word| word.parse::<u32>().expect("expected a number"))
            .collect();
        let min = *row.iter().min()?;
        let max = *row.iter().max()?;
        result += u64::from(max-min);
    }
    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut result: u64 = 0;
    for line in input.lines() {
        let mut row: Vec<u32> = line
            .split_whitespace()
            .map(|word| word.parse::<u32>().expect("expected a number"))
            .collect();
        row.sort_by(|a,b| b.cmp(a));
        for i in 0..row.len() {
            for j in i+1..row.len() {
                if row[i].is_multiple_of(row[j]) {
                    result += u64::from(row[i] / row[j]);
                }
            }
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
        assert_eq!(result, Some(18));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(9));
    }
}
