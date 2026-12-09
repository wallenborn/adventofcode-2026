use std::collections::HashSet;

pub fn easy(input: &str) -> u64 {
    let line: String = input.lines().collect();
    let codes = parse_brackets(&line);
    let ops: Vec<_> = codes.iter().map(|c| make_op(c)).collect();
    let mut all_results = vec![];
    all_results.append(&mut run_no_op(&ops));
    all_results.append(&mut run_one_op(&ops));
    all_results.append(&mut run_two_ops(&ops));
    all_results.append(&mut run_three_ops(&ops));
    distinct(&*all_results).iter().sum::<i64>() as u64
}



pub fn hard(input: &str) -> u64 {
    let line: String = input.lines().collect();
    let codes = parse_brackets(&line);
    let ops: Vec<_> = codes.iter().map(|c| make_op(c)).collect();
    let mut all_results = HashSet::new();
    run_all_ops(&ops, &mut all_results, 0 as i64);
    all_results.iter().sum::<i64>() as u64
}


fn run_no_op(_ops: &Vec<Box<dyn Fn(i64) -> i64>>) -> Vec<i64> {
    vec![0]
}

fn run_one_op(ops: &Vec<Box<dyn Fn(i64) -> i64>>) -> Vec<i64> {
    ops.iter().map(|op| op(0)).collect()
}

fn run_two_ops(ops: &Vec<Box<dyn Fn(i64) -> i64>>) -> Vec<i64> {
    let mut results = vec![];
    for o1 in ops.iter() {
        for o2 in ops.iter() {
            results.push(o2(o1(0)))
        }
    }
    results
}

fn run_three_ops(ops: &Vec<Box<dyn Fn(i64) -> i64>>) -> Vec<i64> {
    let mut results = vec![];
    for o1 in ops.iter() {
        for o2 in ops.iter() {
            for o3 in ops.iter() {
                results.push(o3(o2(o1(0))))
            }
        }
    }
    results
}

fn run_all_ops(ops: &Vec<Box<dyn Fn(i64) -> i64>>, results: &mut HashSet<i64>, current: i64) {
    // Recursion stop conditions: stop if we have more than 4 digits
    // or if we have already seen this number
    if results.contains(&current) || current > 9999 {
        return;
    }
    // Record this result
    results.insert(current);
    // And do recursion for each operation on the list
    for op in ops {
        let next = op(current);
        run_all_ops(ops, results, next);
    }
}


fn distinct(v: &[i64]) -> Vec<i64> {
    let mut seen = HashSet::new();
    v.iter().copied().filter(|x| seen.insert(*x)).collect()
}

fn make_op(token: &str) -> Box<dyn Fn(i64) -> i64> {
    if token.contains("->") {
        let (from, to) = token.split_once("->").unwrap();
        let f = from.parse::<i64>().unwrap();
        let t = to.parse::<i64>().unwrap();
        Some(Box::new(make_replace(f, t))).unwrap()
    } else if token == "oct" {
        Some(Box::new(make_octal())).unwrap()
    } else if token == "bksp" {
        Some(Box::new(make_backspace())).unwrap()
    } else if let Some(rest) = token.strip_prefix('*') {
        let n: i64 = rest.parse().ok().unwrap();
        Some(Box::new(make_multiply(n))).unwrap()
    } else if let Some(rest) = token.strip_prefix('/') {
        let n: i64 = rest.parse().ok().filter(|&n| n != 0).unwrap();
        Some(Box::new(make_divide(n))).unwrap()
    } else {
        let n: i64 = token.parse().ok().unwrap();
        Some(Box::new(make_concat(n))).unwrap()
    }
}

fn parse_brackets(s: &str) -> Vec<&str> {
    s.split('[')
        .skip(1)
        .filter_map(|part| part.split(']').next().filter(|_| part.contains(']')))
        .collect()
}

fn make_add_one() -> impl Fn(i64) -> i64 {
    let add_one = |x: i64| x + 1;
    add_one
}

fn make_concat(parameter: i64) -> impl Fn(i64) -> i64 {
    let p_string: String = parameter.to_string();
    let fun = move |x: i64| -> i64 {
        let s = x.to_string();
        let t = s + &p_string;
        t.parse::<i64>().unwrap()
    };
    fun
}

fn make_multiply(parameter: i64) -> impl Fn(i64) -> i64 {
    let fun = move |x: i64| -> i64 {
        x * parameter
    };
    fun
}

fn make_divide(parameter: i64) -> impl Fn(i64) -> i64 {
    let fun = move |x: i64| -> i64 {
        x / parameter
    };
    fun
}

fn make_replace(from: i64, to: i64) -> impl Fn(i64) -> i64 {
    let from_str: String = from.to_string();
    let to_str: String = to.to_string();
    let fun = move |x: i64| -> i64 {
        let s = x.to_string();
        let t = s.replace(&from_str, &to_str);
        t.parse::<i64>().unwrap()
    };
    fun
}

fn make_octal() -> impl Fn(i64) -> i64 {
    let fun = move |x: i64| -> i64 {
        format!("{x:o}").parse::<i64>().unwrap()
    };
    fun
}

fn make_backspace() -> impl Fn(i64) -> i64 {
    let fun = move |x: i64| -> i64 {
        let mut s: String = x.to_string();
        s.pop();
        s.parse::<i64>().unwrap_or(0)
    };
    fun
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_make_add_one() {
        assert_eq!(make_add_one()(2), 3);
    }

    #[test]
    fn can_make_concat() {
        assert_eq!(make_concat(9)(0), 9);
        assert_eq!(make_concat(9)(5), 59);
        assert_eq!(make_concat(9)(0), 9);
        assert_eq!(make_concat(0)(9), 90);
    }

    #[test]
    fn can_make_multiply() {
        assert_eq!(make_multiply(3)(0), 0);
        assert_eq!(make_multiply(5)(2), 10);
    }

    #[test]
    fn can_make_divide() {
        assert_eq!(make_divide(2)(0), 0);
        assert_eq!(make_divide(7)(16), 2);
    }

    #[test]
    fn can_make_replace() {
        assert_eq!(make_replace(0, 8)(0), 8);
        assert_eq!(make_replace(1, 2)(16), 26);
        assert_eq!(make_replace(1, 2)(111), 222);
    }

    #[test]
    fn can_make_octal() {
        assert_eq!(make_octal()(0), 0);
        assert_eq!(make_octal()(16), 20);
        assert_eq!(make_octal()(42), 52);
    }


    #[test]
    fn can_make_backspace() {
        assert_eq!(make_backspace()(0), 0);
        assert_eq!(make_backspace()(5), 0);
        assert_eq!(make_backspace()(16), 1);
        assert_eq!(make_backspace()(123), 12);
    }

    #[test]
    fn can_parse_brackets() {
        assert_eq!(parse_brackets("[3] [oct] [/7]"), vec!["3", "oct", "/7"]);
    }

    #[test]
    fn can_make_op() {
        let op = make_op("2");
        assert_eq!(op(0), 2);
        assert_eq!(op(1), 12);
    }



    #[test]
    fn easy_example() {
        assert_eq!(easy(include_str!("../inputs/05/easy_example.txt")), 4268);
    }

    #[test]
    fn easy_input() {
        assert_eq!(easy(include_str!("../inputs/05/easy_input.txt")), 26902);
    }

    #[test]
    fn hard_example() {
        assert_eq!(hard(include_str!("../inputs/05/hard_example.txt")), 35332647);
    }

    #[test]
    fn hard_input() {
        assert_eq!(hard(include_str!("../inputs/05/hard_input.txt")), 42615836);
    }
}