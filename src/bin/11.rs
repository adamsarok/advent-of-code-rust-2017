advent_of_code::solution!(11);

/*
Using axial coordinates:

| Direction | Vector (q, r) |
|---|---|
| N | (0, -1) |
| NE | (1, -1) |
| SE | (1, 0) |
| S | (0, 1) |
| SW | (-1, 1) |
| NW | (-1, 0) |

    |q| + |r| + |q+r|
d = ─────────────────
            2
*/

struct Day11Result {
    distance: u64,
    max_distance: u64,
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(solve(input).distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(solve(input).max_distance)
}

fn solve(input: &str) -> Day11Result {
    let mut q = 0i32;
    let mut r = 0i32;
    let mut max_distance = 0u64;
    for dir in input.split(',') {
        match dir {
            "n" => r -= 1,
            "ne" => {
                q += 1;
                r -= 1;
            }
            "se" => q += 1,
            "s" => r += 1,
            "sw" => {
                q -= 1;
                r += 1;
            }
            "nw" => q -= 1,
            _ => panic!("Unknown direction: {dir}"),
        }
        max_distance = max_distance.max(get_distance(q, r));
    }
    Day11Result {
        distance: get_distance(q, r),
        max_distance,
    }
}

fn get_distance(q: i32, r: i32) -> u64 {
    ((q.abs() + r.abs() + (q + r).abs()) / 2) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(0));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }
}
