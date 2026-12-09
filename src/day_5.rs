use std::collections::HashSet;

/// One puzzle operation: a numeric transformation applied to the value so far.
type Op = Box<dyn Fn(i64) -> i64>;

/// Hard's rule: values must stay within four digits, so the walk stops above 9999.
const FOUR_DIGIT_LIMIT: i64 = 9999;

/// Sum of every distinct value reachable by applying the ops at most three times.
pub fn easy(input: &str) -> u64 {
    let ops = ops_from(input);
    let mut results = HashSet::new();
    walk_up_to(&ops, &mut results, 0, 3);
    results.iter().sum::<i64>() as u64
}

/// Sum of every distinct value reachable by applying the ops any number of
/// times, always staying inside the four-digit range.
pub fn hard(input: &str) -> u64 {
    let ops = ops_from(input);
    let mut results = HashSet::new();
    walk_within_range(&ops, &mut results, 0);
    results.iter().sum::<i64>() as u64
}

/// Record every value reachable from `value` in at most `ops_left` further op
/// applications. A value seen before is still explored: it may have been reached
/// at a shallower depth, with more budget left than the earlier visit had.
fn walk_up_to(ops: &[Op], results: &mut HashSet<i64>, value: i64, ops_left: usize) {
    results.insert(value);
    if ops_left == 0 {
        return;
    }
    for op in ops {
        walk_up_to(ops, results, op(value), ops_left - 1);
    }
}

/// Record every value reachable from `value` by applying ops repeatedly, and
/// return once the value leaves the four-digit range or has already been seen.
/// A revisit is a dead end: what follows a value is deterministic, so whatever
/// lies below an already-recorded value is recorded too.
fn walk_within_range(ops: &[Op], results: &mut HashSet<i64>, value: i64) {
    if value > FOUR_DIGIT_LIMIT || !results.insert(value) {
        return;
    }
    for op in ops {
        walk_within_range(ops, results, op(value));
    }
}

/// The op list the input spells out, in the order it spells it out.
fn ops_from(input: &str) -> Vec<Op> {
    let line: String = input.lines().collect();
    parse_brackets(&line).into_iter().map(make_op).collect()
}

fn make_op(token: &str) -> Op {
    if let Some((from, to)) = token.split_once("->") {
        Box::new(make_replace(from.parse().unwrap(), to.parse().unwrap()))
    } else if token == "oct" {
        Box::new(make_octal())
    } else if token == "bksp" {
        Box::new(make_backspace())
    } else if let Some(rest) = token.strip_prefix('*') {
        Box::new(make_multiply(rest.parse().unwrap()))
    } else if let Some(rest) = token.strip_prefix('/') {
        let divisor: i64 = rest.parse().ok().filter(|&n| n != 0).unwrap();
        Box::new(make_divide(divisor))
    } else {
        Box::new(make_concat(token.parse().unwrap()))
    }
}

fn parse_brackets(s: &str) -> Vec<&str> {
    s.split('[')
        .skip(1)
        .filter_map(|part| part.split_once(']'))
        .map(|(token, _)| token)
        .collect()
}

fn make_add_one() -> impl Fn(i64) -> i64 {
    |x: i64| x + 1
}

fn make_concat(parameter: i64) -> impl Fn(i64) -> i64 {
    let p_string: String = parameter.to_string();
    move |x: i64| -> i64 { (x.to_string() + &p_string).parse::<i64>().unwrap() }
}

fn make_multiply(parameter: i64) -> impl Fn(i64) -> i64 {
    move |x: i64| -> i64 { x * parameter }
}

fn make_divide(parameter: i64) -> impl Fn(i64) -> i64 {
    move |x: i64| -> i64 { x / parameter }
}

fn make_replace(from: i64, to: i64) -> impl Fn(i64) -> i64 {
    let from_str: String = from.to_string();
    let to_str: String = to.to_string();
    move |x: i64| -> i64 {
        x.to_string()
            .replace(&from_str, &to_str)
            .parse::<i64>()
            .unwrap()
    }
}

fn make_octal() -> impl Fn(i64) -> i64 {
    move |x: i64| -> i64 { format!("{x:o}").parse::<i64>().unwrap() }
}

fn make_backspace() -> impl Fn(i64) -> i64 {
    move |x: i64| -> i64 {
        let mut s: String = x.to_string();
        s.pop();
        s.parse::<i64>().unwrap_or(0)
    }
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
        assert_eq!(
            hard(include_str!("../inputs/05/hard_example.txt")),
            35332647
        );
    }

    #[test]
    fn hard_input() {
        assert_eq!(hard(include_str!("../inputs/05/hard_input.txt")), 42615836);
    }
}
