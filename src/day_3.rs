use std::collections::HashSet;

pub fn easy(input: &str) -> u64 {
    let map = read_map(input);
    let width: i32 = map.first().unwrap().len() as i32;
    let height: i32 = map.len() as i32;

    println!("Map size: {} times {}", height, width );
    let mut result = 0;
    for i in 0..height {
        for j in 0..width {
            for k in 1..height {
                if is_corner(&map, i, j)
                    && is_corner(&map, i, j + k)
                    && is_corner(&map, i + k, j)
                    && is_corner(&map, i + k, j + k) {
                    result = result + 1;
                }
            }
        }
    }


    return result
}


pub fn hard(input: &str) -> u64 {
    let map = read_map(input);
    let width = map.first().unwrap().len() as i32;
    let height = map.len() as i32;

    println!("Map size: {} times {}", height, width );

    let mut squares: HashSet<[(i32, i32); 4]> = HashSet::new();
    for i in 0..height {
        //println!("{}", i);
        for j in 0..width {
            for k in 1..height {
                for l in -k..=k {
                    if is_corner(&map, i, j)
                        && is_corner(&map, i + l, j + k)
                        && is_corner(&map, i + k, j - l)
                        && is_corner(&map, i + k + l, j + k - l)
                    {
                        let mut corners = [
                            (i, j),
                            (i + l, j + k),
                            (i + k, j - l),
                            (i + k + l, j + k - l),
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


fn read_map(input: &str) -> Vec<String> {
    let mut data: Vec<String> = Vec::new();
    for line in input.lines() {
        data.push(String::from(line));
    };
    return data
}




fn is_corner(map: &Vec<String>, i: i32, j: i32) -> bool {
    if i < 0 || j < 0 || i >= map.len() as i32 || j >= map[0].len() as i32 {
        return false;
    }
    return is_on_map(map, i as usize, j as usize) && is_tree(map, i as usize, j as usize);
}

fn is_tree(map: &Vec<String>, i: usize, j: usize) -> bool {
    let line = map.get(i).unwrap();
    return line.chars().nth(j).unwrap() == '#';
}


fn is_on_map(map: &Vec<String>, i: usize, j: usize) -> bool {
    if i < map.len() {
        let line = map.get(i).unwrap();
        if j < line.len() {
            return true;
        }
    }
    return false;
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

}