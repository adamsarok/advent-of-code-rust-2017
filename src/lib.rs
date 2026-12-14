pub mod template;

// Use this file to add helper functions and additional modules.

pub fn line_to_vec_u32(line: &str) -> Option<Vec<u32>> {
    line
        .split_whitespace()
        .map(|word| word.parse::<u32>().ok())
        .collect()
}
