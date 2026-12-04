use std::cmp::Reverse;
use std::collections::HashMap;

pub fn easy(input: &str) -> u64 {
    let mut freq = frequencies(input);
    freq.sort_by_key(|&(id, count)| (Reverse(count), id));
    product_of_first_three(&freq)
}

pub fn hard(input: &str) -> u64 {
    let mut freq = frequencies(input);
    freq.sort_by_key(|&(id, count)| (count, id));
    product_of_first_three(&freq)
}

fn frequencies(input: &str) -> Vec<(u64, u32)> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        let id = line.trim().parse().expect("each line should be an integer ID");
        *counts.entry(id).or_insert(0) += 1;
    }
    counts.into_iter().collect()
}

fn product_of_first_three(freq: &[(u64, u32)]) -> u64 {
    freq.iter().take(3).map(|&(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_example() {
        assert_eq!(easy(include_str!("../inputs/01/easy_example.txt")), 186276);
    }

    #[test]
    fn easy_input() {
        assert_eq!(easy(include_str!("../inputs/01/easy_input.txt")), 108962172);
    }
    #[test]
    fn hard_example() {
        assert_eq!(hard(include_str!("../inputs/01/hard_example.txt")), 193050);
    }

    #[test]
    fn hard_input() {
        assert_eq!(hard(include_str!("../inputs/01/hard_input.txt")), 7919340);
    }
}
