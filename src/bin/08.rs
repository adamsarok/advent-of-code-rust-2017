use std::collections::HashMap;

advent_of_code::solution!(8);

struct Day08Result {
    current_max_value: u64,
    historic_max_value: u64,
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(solve(input).current_max_value)
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(solve(input).historic_max_value)
}

fn solve(input: &str) -> Day08Result {
    let mut registers: HashMap<String, i32> = HashMap::new();
    let mut max = 0i32;
    for line in input.lines() {
        // b inc 5 if a > 1
        let [
            register,
            operation,
            amount,
            _,
            condition_register,
            operator,
            value,
        ] = line
            .split_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .unwrap();
        let cond_reg_val = *registers.entry(condition_register.to_string()).or_insert(0);
        let target = registers.entry(register.to_string()).or_insert(0); //order matters - * in previous row ends borrow on registers
        let amount: i32 = amount.parse().unwrap();
        let value: i32 = value.parse().unwrap();
        let cond_satisfied = match operator {
            ">" => cond_reg_val > value,
            "<" => cond_reg_val < value,
            "==" => cond_reg_val == value,
            "!=" => cond_reg_val != value,
            "<=" => cond_reg_val <= value,
            ">=" => cond_reg_val >= value,
            _ => panic!("Unknown operator: {operator}"),
        };
        if !cond_satisfied {
            continue;
        }
        match operation {
            "inc" => *target += amount,
            "dec" => *target -= amount,
            _ => panic!("Unknown operation: {operation}"),
        }
        max = max.max(*target);
    }
    Day08Result {
        current_max_value: u64::try_from(*registers.values().max().unwrap())
            .ok()
            .unwrap(),
        historic_max_value: u64::try_from(max).ok().unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(10));
    }
}
