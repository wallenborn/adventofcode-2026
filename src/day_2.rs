
const WAYPOINTS: &'static str = "roygbv";

pub fn easy(input: &str) -> u64 {
    let mut pos: usize = 0; // start at red waypoint
    let mut steps: usize = 0;
    for line in input.lines() {
        line.chars().for_each(|c| {
            let idx = position(c);
            //print!("{}: pos {}, idx {}", c, pos, idx);
            if pos < idx {
                steps += idx - pos;
                pos = idx;
            } else {
                steps += WAYPOINTS.len() + idx - pos;
                pos = idx;
            }
            //println!(" steps {}", steps);
        })
    }
    steps as u64
}

pub fn hard(input: &str) -> u64 {
    let mut pos: usize = 0; // start at red waypoint
    let mut steps: usize = 0;
    for line in input.lines() {
        let rearranged  = rearranged(line);
        rearranged.chars().for_each(|c| {
            let idx = position(c);
            //print!("{}: pos {}, idx {}", c, pos, idx);
            if pos < idx {
                steps += idx - pos;
                pos = idx;
            } else {
                steps += WAYPOINTS.len() + idx - pos;
                pos = idx;
            }
            //println!(" steps {}", steps);
        })
    }
    steps as u64
}

fn rearranged(line: &str) -> String {
    let points = WAYPOINTS.chars().collect::<Vec<char>>();
    let reverse: Vec<char> = WAYPOINTS.chars().rev().collect();
    let mut order: Vec<char> = Vec::new();
    order.push(points[0]);
    for c in &reverse[0..=4] {
        order.push(*c);
    }
    //println!("{:?}", order);
    let mut r = String::new();
    for wp in order {
        let n = line.chars().filter(|c| *c == wp).count();
        r = r + &*wp.to_string().repeat(n)
    }
    println!("{:?}", r);
    r
}

fn position(candidate: char) -> usize {
    WAYPOINTS.chars().position(|c| c == candidate).unwrap()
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
