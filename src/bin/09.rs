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
    let mut is_skip = false;
    for c in input.chars() {
        if is_skip {
            is_skip = false;
        } else {
            match c {
                '!' => is_skip = true,
                '<' => {
                    if is_garbage {
                        garbage_count += 1;
                    } else {
                        is_garbage = true
                    }
                }
                '>' => is_garbage = false,
                '{' => {
                    if is_garbage {
                        garbage_count += 1;
                    } else {
                        group_level += 1
                    }
                }
                '}' => {
                    if is_garbage {
                        garbage_count += 1;
                    } else if group_level > 0 {
                        score += group_level as u64;
                        group_level -= 1;
                    }
                }
                _ => {
                    if is_garbage {
                        garbage_count += 1
                    }
                }
            }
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
