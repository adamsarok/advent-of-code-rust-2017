advent_of_code::solution!(9);

//{{<a!>},{<a!>},{<a!>},{<ab>}} 1 + 2 = 3

struct Day09Result {
    score: u64,
    garbage_count: u64,
}

pub fn part_one(input: &str) -> Option<u64> {
    let result = solve(input);
    Some(result.score)
}

fn solve(input: &str) -> Day09Result {
    let mut score = 0u64;
    let mut garbage_count = 0u64;
    let mut group_level = 0usize;
    let mut is_garbage = false;
    let mut chars = input.chars();
    while let Some(c) = chars.next() {
        match c {
            '!' => {
                chars.next();
            }
            '>' => is_garbage = false,
            _ if is_garbage => garbage_count += 1, // match guard
            '<' => is_garbage = true,
            '{' => group_level += 1,
            '}' if group_level > 0 => {
                score += group_level as u64;
                group_level -= 1;
            }
            _ => {}
        }
    }
    Day09Result {
        score,
        garbage_count,
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let result = solve(input);
    Some(result.garbage_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("<{o'i!a,<{i<a>");
        assert_eq!(result, Some(10));
    }
}
