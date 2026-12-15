use std::collections::HashMap;

advent_of_code::solution!(7);

#[derive(Debug)]
struct Node {
    weight: usize,
    children: Vec<String>,
}

// fwft (72) -> ktlj, cntj, xhth

pub fn part_one(input: &str) -> Option<u64> {
    let graph = build_graph(input);
    let bottom = get_bottom(&graph);
    println!("Bottom program: {bottom}");
    None
}

fn get_bottom(graph: &HashMap<String, Node>) -> &String {
    let bottom = graph
        .keys()
        .find(|key| !graph
            .values()
            .any(|parent| parent.children.contains(key)))
        .unwrap();
    bottom
}

fn build_graph(input: &str) -> HashMap<String, Node> {
    let mut graph: HashMap<String, Node> = HashMap::new();
    for line in input.lines() {
        let (parent, children) = line
            .split_once(" -> ")
            .unwrap_or((line, ""));
        let (key, weight_str) = parent.split_once(" ").unwrap();
        let weight = weight_str.trim_matches(['(', ')']).parse().unwrap();
        graph.insert(key.to_string(),
            Node {
                weight: weight,
                children: children
                    .split(", ")
                    .map(|x| x.to_string())
                    .collect()
        });
    }
    graph
}

pub fn part_two(input: &str) -> Option<u64> {
    let graph = build_graph(input);
    let bottom = get_bottom(&graph);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
