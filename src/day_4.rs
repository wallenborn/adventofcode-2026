

pub fn easy(input: &str) -> u64 {
    let barcodes = read_input(input);
    let mut result = 0;
    for code in barcodes.iter() {
        result += count_easy(code.clone());
    }
    result as u64
}

pub fn hard(input: &str) -> u64 {
    let barcode = read_input_as_one_barcode(input);
    count_easy(barcode.clone())
}


fn compare(code: Barcode, size: usize) -> bool {
    let mut candidates = vec!['?'; size];
    let length = code.colors.len();
    for i in 0..length {
        let color = code.colors[i];
        let candidate = candidates[i % size];
        if color == '?' {
            continue;
        }
        if candidate != '?' && candidate != color {
            return false;
        }
        candidates[i % size] = color;
    }
    return true;
}

fn count_easy(code: Barcode) -> u64 {
    // Try pattern lengths from 1 up to the full length. A size equal to the
    // length always works (every offset holds a single position), so a barcode
    // whose colors never line up under a shorter pattern costs its full length.
    for size in 1..=code.colors.len() {
        if compare(code.clone(), size) {
            return size as u64;
        }
    }
    code.colors.len() as u64
}





struct Barcode {
    colors: Vec<char>, // red (r), orange (o), yellow (y), green (g), blue (b), violet (v), and unknown (?)
}

impl Barcode {

    fn clone(&self) -> Barcode {
        Barcode { colors: self.colors.clone() }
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
    fn can_count_instructions_easy() {
        assert_eq!(count_easy(Barcode { colors: "rgbrgbrgbr".chars().collect() }), 3);
        assert_eq!(count_easy(Barcode { colors: "?rv".chars().collect() }), 2);
        assert_eq!(count_easy(Barcode { colors: "o??v???y".chars().collect() }), 5);
        assert_eq!(count_easy(Barcode { colors: "??bg?v??".chars().collect() }), 4);
        assert_eq!(count_easy(Barcode { colors: "??b?????".chars().collect() }), 1);
        assert_eq!(count_easy(Barcode { colors: "???".chars().collect() }), 1);
        // No shorter pattern lines up, so it costs the whole barcode.
        assert_eq!(count_easy(Barcode { colors: "gb".chars().collect() }), 2);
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