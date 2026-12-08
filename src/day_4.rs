
const ALL_COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];


pub fn easy(input: &str) -> u64 {
    let barcodes = read_input(input);
    let mut result = 0;
    for code in barcodes.iter() {
        println!("{}", code.to_string());
        let empty: Vec<char> = Vec::new();
        result += count_easy(code.clone(), empty);
    }
    result as u64
}

pub fn hard(input: &str) -> u64 {
    let barcode = read_input_as_one_barcode(input);
    barcode.colors.len() as u64
}



fn count_easy(code: Barcode, candidate: Vec<char>) -> u64 {
    if code.can_print_sequence(candidate.clone()) {
        return candidate.len() as u64;
    }
    let next_char = code.colors.get(candidate.len()).unwrap();
    if *next_char == '?' {
        return ALL_COLORS
            .map(|c| {
                let mut next_candidate: Vec<char> = candidate.clone();
                next_candidate.push(c);
                next_candidate
            })
            .map(|n| count_easy(code.clone(), n))
            .iter().copied().min().unwrap();
    } else {
        let mut next_candidate: Vec<char> = candidate.clone();
        next_candidate.push(*next_char);
        return count_easy(code, next_candidate);
    }
}


fn count_instructions_recursively(code: Barcode) -> usize {
    if code.colors.iter().all(|&c| c == '?') {
        return 1
    }
    let unknown_pos = match code.colors.iter().position(|&c| c == '?') {
        Some(i) => i as isize,
        None => -1
    };
    if unknown_pos == -1 {
        return code.count_instructions()
    } else {
        return ALL_COLORS.map(|c| replace_first(&code.colors, '?', c))
            .map(|v| Barcode{ colors: v })
            .map(|code| count_instructions_recursively(code))
            .iter().copied().min().unwrap() as usize;
    }
}

fn replace_first(v: &[char], old: char, new: char) -> Vec<char> {
    let mut out = v.to_vec();
    if let Some(i) = out.iter().position(|&c| c == old) {
        out[i] = new;
    }
    out
}

struct Barcode {
    colors: Vec<char>, // red (r), orange (o), yellow (y), green (g), blue (b), violet (v), and unknown (?)
}

impl Barcode {
    fn to_string(&self) -> String {
        self.colors.iter().collect()
    }

    fn clone(&self) -> Barcode {
        Barcode { colors: self.colors.clone() }
    }

    fn count_instructions(&self) -> usize {
        for i in 1..self.colors.len() {
            if self.can_print(i) {
                return i;
            }
        }
        return self.colors.len();
    }

    fn can_print(&self, num: usize) -> bool {
        for idx in 0..self.colors.len() {
            if self.colors[idx] != self.colors[idx % num] {
                return false;
            }
        }
        true
    }

    fn can_print_sequence(&self, candidate: Vec<char>) -> bool {
        let len = candidate.len();
        if len == 0 {
            return false;
        }
        for idx in 0..self.colors.len() {
            if self.colors[idx] != candidate[idx % len] && self.colors[idx] != '?' {
                return false;
            }
        }
        true

    }
}

fn read_input(input: &str) -> Vec<Barcode> {
    let mut barcodes = Vec::<Barcode>::new();
    let lines: Vec<&str> = input.lines().collect();
    for line in lines.iter() {
        let chars = line.chars().collect::<Vec<_>>();
        barcodes.push(Barcode { colors: chars });
    }
    barcodes
}


fn read_input_as_one_barcode(input: &str) -> Barcode {
    let lines: Vec<&str> = input.lines().collect();
    let flat = lines.concat();
    let chars = flat.chars().collect::<Vec<_>>();
    Barcode { colors: chars }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_count_instructions() {
        let barcode = Barcode { colors: "rgbrgbrgbr".chars().collect() };
        assert_eq!(barcode.count_instructions(), 3);
    }

    #[test]
    fn can_count_instructions_easy() {
        let empty: Vec<char> = Vec::new();
        assert_eq!(count_easy(Barcode { colors: "rgbrgbrgbr".chars().collect() }, empty.clone()), 3);
        assert_eq!(count_easy(Barcode { colors: "?rv".chars().collect() }, empty.clone()), 2);
        assert_eq!(count_easy(Barcode { colors: "o??v???y".chars().collect() }, empty.clone()), 5);
        assert_eq!(count_easy(Barcode { colors: "??bg?v??".chars().collect() }, empty.clone()), 4);
        assert_eq!(count_easy(Barcode { colors: "??b?????".chars().collect() }, empty.clone()), 1);
        assert_eq!(count_easy(Barcode { colors: "???".chars().collect() }, empty.clone()), 1);
    }


    #[test]
    fn can_count_instructions_recursively() {
        assert_eq!(count_instructions_recursively(Barcode { colors: "rgbrgbrgbr".chars().collect() }), 3);
        assert_eq!(count_instructions_recursively(Barcode { colors: "?rv".chars().collect() }), 2);
        assert_eq!(count_instructions_recursively(Barcode { colors: "o??v???y".chars().collect() }), 5);
        assert_eq!(count_instructions_recursively(Barcode { colors: "??bg?v??".chars().collect() }), 4);
        assert_eq!(count_instructions_recursively(Barcode { colors: "??b?????".chars().collect() }), 1);
        assert_eq!(count_instructions_recursively(Barcode { colors: "???".chars().collect() }), 1);
    }


    #[test]
    fn can_print_with_sequence() {
        let barcode = Barcode { colors: "rgbrgbrgbr".chars().collect() };
        assert_eq!(barcode.can_print_sequence("r".chars().collect()), false);
        assert_eq!(barcode.can_print_sequence("rgb".chars().collect()), true);
    }

    #[test]
    fn can_print_with_sequence_and_unknowns() {
        let barcode = Barcode { colors: "?rv".chars().collect() };
        assert_eq!(barcode.can_print_sequence("r".chars().collect()), false);
        assert_eq!(barcode.can_print_sequence("rv".chars().collect()), false);
        assert_eq!(barcode.can_print_sequence("vr".chars().collect()), true);
    }

    #[test]
    fn easy_example() {
        assert_eq!(easy(include_str!("../inputs/04/easy_example.txt")), 16);
    }

    #[test]
    fn hard_example() {
        assert_eq!(hard(include_str!("../inputs/04/hard_example.txt")), 16);
    }




}