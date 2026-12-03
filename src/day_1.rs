use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::BufRead;
use std::path::Path;

pub fn easy(input: &Path) {
    //println!("Day 1 easy, input from {}", input.display());

    let mut items: HashMap<u64, u32> = HashMap::new();

    if let Ok(lines) = read_lines(input) {
        for line in lines.map_while(Result::ok) {
            //println!("{}", line.trim());
            let id = line.parse::<u64>().unwrap();
            if items.contains_key(&id) {
                items.insert(id, items.get(&id).unwrap() + 1);
            } else {
                items.insert(id, 1);
            }
        }
    }
    //dbg!(&items);
    let mut freq: Vec<_> = items.iter().collect();
    freq.sort_by(|a, b| b.1.cmp(a.1));
    let top_three: Vec<_> = freq.iter()
        .take(3)
        .map(|item| item.0)
        .collect();
    let mut result: u64 = 1;
    for k in top_three {
        //println!("{}", k);
        result = result * k;
    }
    println!("Result is {}", result);
}


pub(crate) fn hard(input: &Path) {
    //println!("Day 1 hard, input from {}", input.display());

    let mut items: HashMap<u64, u32> = HashMap::new();

    if let Ok(lines) = read_lines(input) {
        for line in lines.map_while(Result::ok) {
            //println!("{}", line.trim());
            let id = line.parse::<u64>().unwrap();
            if items.contains_key(&id) {
                items.insert(id, items.get(&id).unwrap() + 1);
            } else {
                items.insert(id, 1);
            }
        }
    }
    //dbg!(&items);
    let mut freq: Vec<_> = items.iter().collect();
    freq.sort_by(|a, b| a.1.cmp(b.1));
    let top_three: Vec<_> = freq.iter()
        .take(3)
        .map(|item| item.0)
        .collect();
    let mut result: u64 = 1;
    for k in top_three {
        //println!("{}", k);
        result = result * k;
    }
    println!("Result is {}", result);}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}
