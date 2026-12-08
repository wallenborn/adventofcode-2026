use std::collections::HashSet;

pub fn easy(input: &str) -> u64 {
    let map = read_map(input);
    let width = map.width;
    let height = map.height;

    println!("Map size: {} times {}", height, width);

    let mut result = 0;
    for i in 0..height {
        for j in 0..width {
            if !map.tree(i, j) {
                continue;
            }
            // for all four corners to be on the map: i + k < height, j + k < width
            let kmax = (height - 1 - i).min(width - 1 - j);
            for k in 1..=kmax {
                if map.tree(i, j + k) && map.tree(i + k, j) && map.tree(i + k, j + k) {
                    result += 1;
                }
            }
        }
    }

    result
}

pub fn hard(input: &str) -> u64 {
    let map = read_map(input);
    let width = map.width;
    let height = map.height;

    println!("Map size: {} times {}", height, width);

    // Rotated squares: corners (i, j), (i + l, j + k), (i + k, j - l), (i + k + l, j + k - l),
    // for every k >= 1 and every l in [-k, k].
    let mut squares: HashSet<[(usize, usize); 4]> = HashSet::new();
    for i in 0..height {
        for j in 0..width {
            if !map.tree(i, j) {
                continue;
            }
            // For corner (i + l, j + k) and (i + k, j - l) to be on the map at all,
            // k must satisfy k <= height - 1 - i and k <= width - 1 - j.
            let kmax = (height - 1 - i).min(width - 1 - j);
            for k in 1..=kmax {
                // Clamp l to the range that keeps all four corners on the map:
                //   i + l, i + k, i + k + l in [0, height)
                //   j + k, j - l, j + k - l in [0, width)
                let lo = (-(k as isize))
                    .max(-(i as isize))
                    .max(j as isize + k as isize - (width as isize - 1));
                let hi = (k as isize)
                    .min(height as isize - 1 - i as isize - k as isize)
                    .min(j as isize);
                for l in lo..=hi {
                    let r2 = (i as isize + l) as usize;
                    let c2 = j + k;
                    let r3 = i + k;
                    let c3 = (j as isize - l) as usize;
                    let r4 = (i + k) as isize + l;
                    let c4 = (j + k) as isize - l;
                    if map.trees[r2 * width + c2]
                        && map.trees[r3 * width + c3]
                        && map.trees[r4 as usize * width + c4 as usize]
                    {
                        let mut corners = [
                            (i, j),
                            (r2, c2),
                            (r3, c3),
                            (r4 as usize, c4 as usize),
                        ];
                        corners.sort();
                        squares.insert(corners);
                    }
                }
            }
        }
    }
    squares.len() as u64
}

struct Map {
    width: usize,
    height: usize,
    /// Row-major flat grid of "this square holds a tree" flags.
    trees: Vec<bool>,
}

impl Map {
    #[inline]
    fn tree(&self, i: usize, j: usize) -> bool {
        self.trees[i * self.width + j]
    }
}

fn read_map(input: &str) -> Map {
    let lines: Vec<&str> = input.lines().collect();
    let width = lines.first().map(|line| line.len()).unwrap_or(0);
    let height = lines.len();

    let mut trees = vec![false; width * height];
    for (i, line) in lines.iter().enumerate() {
        let row = i * width;
        for (j, byte) in line.bytes().take(width).enumerate() {
            trees[row + j] = byte == b'#';
        }
    }

    Map {
        width,
        height,
        trees,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_example_1() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_1.txt")), 1);
    }

    #[test]
    fn easy_example_2() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_2.txt")), 1);
    }

    #[test]
    fn easy_example_3() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_3.txt")), 1);
    }

    #[test]
    fn easy_example_4() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_4.txt")), 1);
    }

    #[test]
    fn easy_example_5() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_5.txt")), 2);
    }

    #[test]
    fn easy_example_6() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_6.txt")), 2);
    }

    #[test]
    fn easy_example_7() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_7.txt")), 2);
    }

    #[test]
    fn easy_example_8() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_8.txt")), 2);
    }

    #[test]
    fn easy_example_9() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_9.txt")), 5);
    }

    #[test]
    fn easy_example_10() {
        assert_eq!(easy(include_str!("../inputs/03/easy_example_10.txt")), 30);
    }

    #[test]
    fn hard_example_1() {
        assert_eq!(hard(include_str!("../inputs/03/hard_example_1.txt")), 1);
    }

    #[test]
    fn hard_example_2() {
        assert_eq!(hard(include_str!("../inputs/03/hard_example_2.txt")), 1);
    }

    #[test]
    fn hard_example_3() {
        assert_eq!(hard(include_str!("../inputs/03/hard_example_3.txt")), 1);
    }

    #[test]
    fn hard_example_4() {
        assert_eq!(hard(include_str!("../inputs/03/hard_example_4.txt")), 1);
    }

    #[test]
    fn hard_example_5() {
        assert_eq!(hard(include_str!("../inputs/03/hard_example_5.txt")), 6);
    }

    #[test]
    fn hard_example_6() {
        assert_eq!(hard(include_str!("../inputs/03/hard_example_6.txt")), 6);
    }

    #[test]
    fn hard_example_7() {
        assert_eq!(hard(include_str!("../inputs/03/hard_example_7.txt")), 5);
    }

    #[test]
    fn hard_example_8() {
        assert_eq!(hard(include_str!("../inputs/03/hard_example_8.txt")), 196);
    }

    #[test]
    fn hard_input() {
        assert_eq!(hard(include_str!("../inputs/03/hard_input.txt")), 972);
    }

}
