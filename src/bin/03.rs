advent_of_code::solution!(3);

/*
spiral memory: concentric squares 1x1,3x3,5x5 - 8 is in 3x3 square
max of a square is in the bottom right corner
17  16  15  14  13
18   5   4   3  12
19   6   1   2  11
20   7   8   9  10
21  22  23---> ...
*/

pub fn part_one(input: &str) -> Option<u64> {
    //find which size
    let target: i32 = input.trim().parse::<i32>().ok()?;
    let mut size: i32 = 1;
    while target > size.pow(2) {
        size += 2;
    }
    //start at x: size / 2, y: -(size/2)
    let mut curr = size.pow(2);
    let mut x = size / 2;
    let mut y = -x;
    let dx = [-1, 0, 1, 0];
    let dy = [0, 1, 0, -1];
    let mut direction = 0; //L, U, R, D
    let mut steps = 0;
    while curr > target {
        //step through spiral
        x += dx[direction];
        y += dy[direction];
        curr -= 1;
        steps += 1;
        if steps == size - 1 {
            direction += 1;
            steps = 0;
        }
    }
    Some(u64::from(x.unsigned_abs()) + u64::from(y.unsigned_abs()))
}

/*
147  142  133  122   59
304    5    4    2   57
330   10    1    1   54
351   11   23   25   26
362  747  806  854  905
*/

pub fn part_two(input: &str) -> Option<u64> {
    let target = input.trim().parse::<u64>().ok()?;
    if target == 0 {
        return Some(1);
    }

    //converts an array of key-value pairs into a hashmap - only one pair (0,0):1u64
    let mut grid = std::collections::HashMap::from([((0, 0), 1u64)]);
    let (mut x, mut y) = (0i32, 0i32);
    let mut length = 1;
    loop {
        // Each pair of turns increases the side length by one.
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            for _ in 0..length {
                x += dx;
                y += dy;
                let mut value = 0u64;
                // The center is still empty, so only its neighbors contribute.
                for nx in x - 1..=x + 1 {
                    for ny in y - 1..=y + 1 {
                        if let Some(&neighbor) = grid.get(&(nx, ny)) {
                            value = value.checked_add(neighbor)?;
                        }
                    }
                }
                if value > target {
                    return Some(value);
                }
                grid.insert((x, y), value);
            }
            if dy != 0 {
                length += 1;
            }
        }
    }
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
        assert_eq!(part_two("0"), Some(1));
        assert_eq!(part_two("1"), Some(2));
        assert_eq!(part_two("23"), Some(25));
        assert_eq!(part_two("747"), Some(806));
    }
}
