pub fn part1(contents: &str) -> i64 {
    let steps = parse_steps(contents);
    calculate_distance(&steps)
}

pub fn part2(contents: &str) -> i64 {
    let mut steps = parse_steps(contents);
    steps.sort_by(|a, b| {
        if *a != *b && *a == 0 {
            std::cmp::Ordering::Less
        } else if *a != *b && *b == 0 {
            std::cmp::Ordering::Greater
        } else {
            b.cmp(a)
        }
    });

    calculate_distance(&steps)
}

fn parse_steps(contents: &str) -> Vec<i64> {
    contents
        .trim()
        .chars()
        .map(|c| match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid color"),
        })
        .collect::<Vec<_>>()
}

fn calculate_distance(steps: &[i64]) -> i64 {
    let mut position = 0;
    let mut distance = 0;
    for step in steps {
        let mut next_distance = step - position;
        if next_distance <= 0 {
            next_distance += 6;
        }
        position = *step;
        distance += next_distance;
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
