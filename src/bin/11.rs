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
    distance: u32,
    max_distance: u32,
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(solve(input).distance as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(solve(input).max_distance as u64)
}

fn solve(input: &str) -> Day11Result {
    let mut q = 0i32;
    let mut r = 0i32;
    let mut max_distance = 0u32;
    for dir in input.split(',') {
        let (dq, dr) = match dir {
            "n" => (0, -1),
            "ne" => (1, -1),
            "se" => (1, 0),
            "s" => (0, 1),
            "sw" => (-1, 1),
            "nw" => (-1, 0),
            _ => panic!("Unknown direction: {dir}"),
        };
        q += dq;
        r += dr;
        max_distance = max_distance.max(distance(q, r));
    }
    Day11Result {
        distance: distance(q, r),
        max_distance,
    }
}

fn distance(q: i32, r: i32) -> u32 {
    (q.unsigned_abs() + r.unsigned_abs() + (q + r).unsigned_abs()) / 2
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
