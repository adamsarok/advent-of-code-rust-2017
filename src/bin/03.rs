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
    let target:i32 = input.trim().parse::<i32>().ok()?;
    let mut size:i32 = 1;
    while target > size.pow(2) {
        size += 2;
    }
    //start at x: size / 2, y: -(size/2)
    let mut curr = size.pow(2);
    let mut x = size / 2;
    let mut y = - x;
    let dx= [-1, 0, 1, 0];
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
    Some(u64::from(x.unsigned_abs()) +u64::from(y.unsigned_abs()))
}

/*
147  142  133  122   59
304    5    4    2   57
330   10    1    1   54
351   11   23   25   26
362  747  806  854  905
*/

pub fn part_two(input: &str) -> Option<u64> {
    //walk through spiral
    let target:u64 = input.trim().parse::<u64>().ok()?;
    let mut size:i32 = 1;
    let mut curr:u64 = 1;
    let gridSize = target.ilog10() as usize + 1; //guess
    let mut x:usize = gridSize / 2;
    let mut y:usize = gridSize / 2;
    let dx:[i32; 4] = [-1, 0, 1, 0];
    let dy:[i32; 4] = [0, 1, 0, -1];
    let mut direction = 0; //R 1, U, L, D, R, U
    let mut steps = 0;
    let mut grid = vec![vec![0u64; gridSize]; gridSize];
    while curr < target {
        x += dx[direction] as usize;
        y += dy[direction] as usize;
        curr = get_neighbors(&grid,x,y)?;
        grid[x][y] = curr;
        steps += 1;
        if steps == size - 1 {
            if direction == 3 {
                direction = 0;
                size += 2;
            }
            direction += 1;
            steps = 0;
        }
    }
    Some(curr)
}

fn get_neighbors(grid: &[Vec<u64>], x: usize, y: usize) -> Option<u64> {
    Some(
        grid[x-1][y-1] +
        grid[x][y-1] +
        grid[x+1][y-1] +
        grid[x+1][y] +
        grid[x-1][y] +
        grid[x][y-1] +
        grid[x-1][y+1] +
        grid[x][y+1] +
        grid[x+1][y+1]
    )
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
