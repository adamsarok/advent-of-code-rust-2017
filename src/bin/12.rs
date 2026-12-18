use std::collections::{HashMap, HashSet};

advent_of_code::solution!(12);

type Graph = HashMap<usize, Vec<usize>>;

//1980 <-> 251, 1344, 1436, 1918
pub fn part_one(input: &str) -> Option<u64> {
    let mut result: HashSet<usize> = HashSet::new();
    let graph = build_graph(input);
    collect_children(&graph, &0, &mut result);
    Some(result.len() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let graph = build_graph(input);
    let mut groups: Graph = HashMap::new();
    for key in graph.keys() {
        if !groups.iter().any(|g| g.1.contains(key)) {
            let mut children: HashSet<usize> = HashSet::new();
            collect_children(&graph, key, &mut children);
            groups.insert(*key, Vec::from_iter(children));
        }
    }
    Some(groups.len() as u64)
}

fn build_graph(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();
    for line in input.lines() {
        let (parent, children) = line.split_once(" <-> ").unwrap();
        graph.insert(
            parent.parse::<usize>().unwrap(),
            children
                .split(", ")
                .map(|c| c.parse::<usize>().unwrap())
                .collect(),
        );
    }
    graph
}

fn collect_children(graph: &Graph, of: &usize, result: &mut HashSet<usize>) {
    for c in &graph[of] {
        if result.insert(*c) {
            collect_children(graph, c, result);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2));
    }
}
