pub fn easy(input: &str) -> u64 {
    read_input(input).iter().map(count_easy).sum()
}

pub fn hard(input: &str) -> u64 {
    count_easy(&read_input_as_one_barcode(input))
}

/// A barcode is an ordered run of colors: red (r), orange (o), yellow (y),
/// green (g), blue (b), violet (v). A `?` stands for an illegible slot.
struct Barcode {
    colors: Vec<char>,
}

impl Barcode {
    fn new(colors: &str) -> Barcode {
        Barcode {
            colors: colors.chars().collect(),
        }
    }
}

/// Can a pattern of `size` colors, looped and cut off at the barcode's length,
/// reproduce this barcode? One pattern position owns each offset mod `size`, so
/// every legible color sharing an offset must agree. Illegible (`?`) slots may
/// resolve to whatever color is convenient.
fn compare(code: &Barcode, size: usize) -> bool {
    (0..size).all(|offset| {
        let mut first = None;
        for &color in code.colors.iter().skip(offset).step_by(size) {
            if color == '?' {
                continue;
            }
            match first {
                Some(c) if c != color => return false,
                _ => first = Some(color),
            }
        }
        true
    })
}

/// The fewest instructions that reproduce this barcode. Lengths run up to the
/// full barcode: a length-sized pattern always works (each offset holds a single
/// position), so a barcode that never lines up under a shorter pattern costs its
/// whole length.
fn count_easy(code: &Barcode) -> u64 {
    (1..=code.colors.len())
        .find(|&size| compare(code, size))
        .unwrap_or(code.colors.len()) as u64
}

fn read_input(input: &str) -> Vec<Barcode> {
    input.lines().map(Barcode::new).collect()
}

fn read_input_as_one_barcode(input: &str) -> Barcode {
    let flattened: String = input.lines().collect();
    Barcode::new(&flattened)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_count_instructions_easy() {
        assert_eq!(count_easy(&Barcode::new("rgbrgbrgbr")), 3);
        assert_eq!(count_easy(&Barcode::new("?rv")), 2);
        assert_eq!(count_easy(&Barcode::new("o??v???y")), 5);
        assert_eq!(count_easy(&Barcode::new("??bg?v??")), 4);
        assert_eq!(count_easy(&Barcode::new("??b?????")), 1);
        assert_eq!(count_easy(&Barcode::new("???")), 1);
        // No shorter pattern lines up, so it costs the whole barcode.
        assert_eq!(count_easy(&Barcode::new("gb")), 2);
    }

    #[test]
    fn easy_example() {
        assert_eq!(easy(include_str!("../inputs/04/easy_example.txt")), 16);
    }

    #[test]
    fn easy_input() {
        assert_eq!(easy(include_str!("../inputs/04/easy_input.txt")), 8148);
    }

    #[test]
    fn hard_example() {
        assert_eq!(hard(include_str!("../inputs/04/hard_example.txt")), 16);
    }

    #[test]
    fn hard_input() {
        assert_eq!(hard(include_str!("../inputs/04/hard_input.txt")), 1705);
    }
}
