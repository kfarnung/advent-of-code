use std::collections::HashSet;

pub fn part1(contents: &str) -> i64 {
    let operations = parse_operations(contents);
    let mut seen = HashSet::new();
    operation_permutations_depth(&operations, 0, 3, &mut seen, 0);
    seen.iter().sum()
}

pub fn part2(_contents: &str) -> i64 {
    let operations = parse_operations(_contents);
    let mut seen = HashSet::new();
    operation_permutations_digits(&operations, 10000, &mut seen, 0);
    seen.iter().sum()
}

fn parse_operations(contents: &str) -> Vec<Operation> {
    contents
        .split_whitespace()
        .filter_map(parse_operation)
        .collect()
}

fn operation_permutations_depth(
    operations: &[Operation],
    depth: usize,
    max_depth: usize,
    seen: &mut HashSet<i64>,
    value: i64,
) {
    for operation in operations {
        let new_value = apply_operation(value, operation);
        seen.insert(new_value);
        if depth + 1 < max_depth {
            operation_permutations_depth(operations, depth + 1, max_depth, seen, new_value);
        }
    }
}

fn operation_permutations_digits(
    operations: &[Operation],
    max_value: i64,
    seen: &mut HashSet<i64>,
    value: i64,
) {
    for operation in operations {
        let new_value = apply_operation(value, operation);
        if new_value >= max_value || seen.contains(&new_value) {
            continue;
        }
        seen.insert(new_value);
        operation_permutations_digits(operations, max_value, seen, new_value);
    }
}

enum Operation {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Oct,
    Backspace,
}

fn parse_operation(op: &str) -> Option<Operation> {
    if op.starts_with('[') && op.ends_with(']') {
        let inner = &op[1..op.len() - 1];
        if let Some(rest) = inner.strip_prefix('*') {
            if let Ok(n) = rest.parse::<i64>() {
                return Some(Operation::Multiply(n));
            }
        } else if let Some(rest) = inner.strip_prefix('/') {
            if let Ok(n) = rest.parse::<i64>() {
                return Some(Operation::Divide(n));
            }
        } else if let Some(rest) = inner.split_once("->") {
            if let (Ok(a), Ok(b)) = (rest.0.parse::<i64>(), rest.1.parse::<i64>()) {
                return Some(Operation::Replace(a, b));
            }
        } else if inner == "oct" {
            return Some(Operation::Oct);
        } else if inner == "bksp" {
            return Some(Operation::Backspace);
        } else if let Ok(n) = inner.parse::<i64>() {
            return Some(Operation::Append(n));
        }
    }
    panic!("Invalid operation: {}", op)
}

fn apply_operation(value: i64, op: &Operation) -> i64 {
    match op {
        Operation::Append(n) => value * 10 + n,
        Operation::Multiply(n) => value * n,
        Operation::Divide(n) => value / n,
        Operation::Replace(a, b) => replace_digit(value, *a, *b),
        Operation::Oct => to_octal(value),
        Operation::Backspace => value / 10,
    }
}

fn to_octal(value: i64) -> i64 {
    let mut result = 0;
    let mut multiplier = 1;
    let mut n = value;
    while n > 0 {
        result += (n % 8) * multiplier;
        n /= 8;
        multiplier *= 10;
    }
    result
}

fn replace_digit(value: i64, old: i64, new: i64) -> i64 {
    let mut result = 0;
    let mut multiplier = 1;
    let mut n = value;
    if n == 0 && old == 0 {
        return new;
    }
    while n > 0 {
        let digit = n % 10;
        if digit == old {
            result += new * multiplier;
        } else {
            result += digit * multiplier;
        }
        n /= 10;
        multiplier *= 10;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let line = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(line), 4268);
    }

    #[test]
    fn test_part2() {
        let line = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(line), 35332647);
    }
}
