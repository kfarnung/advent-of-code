use std::collections::HashMap;

pub fn part1(contents: &str) -> i64 {
    solve(contents, false)
}

pub fn part2(contents: &str) -> i64 {
    solve(contents, true)
}

fn parse_i64(s: &str) -> i64 {
    str::parse(s).unwrap()
}

fn enumerate_input(contents: &str) -> impl Iterator<Item = (usize, i64)> + '_ {
    contents.lines().map(parse_i64).enumerate()
}

fn count_occurrences(contents: &str) -> HashMap<i64, i64> {
    let mut counts = HashMap::new();
    for value in enumerate_input(contents) {
        counts.entry(value.1).and_modify(|e| *e += 1).or_insert(1);
    }
    counts
}

fn sort_counts(counts: &HashMap<i64, i64>, ascending: bool) -> Vec<(&i64, &i64)> {
    let mut pairs: Vec<_> = counts.iter().collect();
    if ascending {
        pairs.sort_by(|a, b| a.1.cmp(b.1));
    } else {
        pairs.sort_by(|a, b| b.1.cmp(a.1));
    }
    pairs
}

fn solve(contents: &str, ascending: bool) -> i64 {
    let counts = count_occurrences(contents);
    let pairs = sort_counts(&counts, ascending);
    pairs.iter().take(3).map(|(k, _v)| *k).product()
}

#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;

    #[test]
    fn test_part1() {
        let lines = vec![
            "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78",
            "57", "45", "57", "76", "43", "43", "76",
        ];

        assert_eq!(part1(&lines.join("\n")), 186276);
    }

    #[test]
    fn test_part2() {
        let lines = vec![
            "57", "57", "55", "57", "76", "78", "57", "45", "43", "78", "43", "76", "43", "78",
            "57", "45", "57", "76", "43", "43", "76",
        ];

        assert_eq!(part2(&lines.join("\n")), 193050);
    }
}
