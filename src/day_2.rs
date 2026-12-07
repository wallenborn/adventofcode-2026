const WAYPOINTS: &str = "roygbv";

pub fn easy(input: &str) -> u64 {
    walk(input.lines())
}

pub fn hard(input: &str) -> u64 {
    walk(input.lines().map(rearranged))
}

/// Steps taken while following the waypoints of each line in order, starting
/// from red (position 0).
fn walk<I, L>(lines: I) -> u64
where
    I: Iterator<Item = L>,
    L: AsRef<str>,
{
    let mut pos: usize = 0; // start at red waypoint
    let mut steps: usize = 0;
    for line in lines {
        let line: &str = line.as_ref();
        for c in line.chars() {
            let idx = position(c);
            steps += if pos < idx {
                idx - pos
            } else {
                WAYPOINTS.len() + idx - pos
            };
            pos = idx;
        }
    }
    steps as u64
}

/// Rearranges a line into the hard level's order: red first, then the
/// remaining waypoints in reverse (`r`, `v`, `b`, `g`, `y`, `o`).
fn rearranged(line: &str) -> String {
    let waypoints: Vec<char> = WAYPOINTS.chars().collect();
    let order = std::iter::once(waypoints[0]).chain(waypoints[1..].iter().rev().copied());

    let mut out = String::new();
    for wp in order {
        let n = line.chars().filter(|&c| c == wp).count();
        out.extend(std::iter::repeat(wp).take(n));
    }
    out
}

fn position(candidate: char) -> usize {
    WAYPOINTS
        .chars()
        .position(|c| c == candidate)
        .expect("waypoint must be one of WAYPOINTS")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_example_1() {
        assert_eq!(easy(include_str!("../inputs/02/easy_example_1.txt")), 11);
    }

    #[test]
    fn easy_example_2() {
        assert_eq!(easy(include_str!("../inputs/02/easy_example_2.txt")), 30);
    }

    #[test]
    fn easy_example_3() {
        assert_eq!(easy(include_str!("../inputs/02/easy_example_3.txt")), 35);
    }

    #[test]
    fn easy_input() {
        assert_eq!(easy(include_str!("../inputs/02/easy_input.txt")), 3362);
    }

    #[test]
    fn hard_example_1() {
        assert_eq!(hard(include_str!("../inputs/02/hard_example_1.txt")), 33);
    }

    #[test]
    fn hard_example_2() {
        assert_eq!(hard(include_str!("../inputs/02/hard_example_2.txt")), 55);
    }

    #[test]
    fn hard_example_3() {
        assert_eq!(hard(include_str!("../inputs/02/hard_example_3.txt")), 103);
    }

    #[test]
    fn hard_input() {
        assert_eq!(hard(include_str!("../inputs/02/hard_input.txt")), 5509);
    }
}
