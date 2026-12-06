use aoc2026::days::day06::{part1, part2};

#[test]
fn test_part1() {
    let content = std::include_str!("../../private/inputs/2026/day06.txt");
    assert_eq!(part1(content), 1282);
}

#[test]
fn test_part2() {
    let content = std::include_str!("../../private/inputs/2026/day06.txt");
    assert_eq!(part2(content), (42, 37));
}
