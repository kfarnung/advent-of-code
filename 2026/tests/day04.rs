use aoc2026::days::day04::{part1, part2};

#[test]
fn test_part1() {
    let content = std::include_str!("../../private/inputs/2026/day04.txt");
    assert_eq!(part1(content), 8005);
}

#[test]
fn test_part2() {
    let content = std::include_str!("../../private/inputs/2026/day04.txt");
    assert_eq!(part2(content), 1965);
}
