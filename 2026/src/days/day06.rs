use std::collections::{HashMap, HashSet};

pub fn part1(contents: &str) -> i64 {
    let mut graph = build_graph(contents);
    while graph.len() > 1 {
        let graph_copy = graph.clone();
        let mut edge_counts: Vec<_> = graph_copy.iter().map(|(k, v)| (k, v.len())).collect();
        edge_counts.sort_by_key(|(_, count)| *count);

        for (k, v) in edge_counts {
            if v == 4 {
                break;
            }

            if let Some(neighbors) = graph.remove(k) {
                for neighbor in neighbors {
                    if let Some(neighbor_neighbors) = graph.get_mut(&neighbor) {
                        neighbor_neighbors.remove(k);
                    }
                }
            }
        }
    }
    graph.keys().copied().next().unwrap()
}

pub fn part2(contents: &str) -> (i64, i64) {
    let graph = build_graph(contents);
    let mut grid = HashMap::new();
    let mut placed = HashSet::new();

    // Place the three corner pieces.
    let mut current = find_corner(&graph);
    let mut position = (0, 0);
    grid.insert(position, current);
    placed.insert(current);

    let unplaced_neighbors = find_unplaced_neighbors(&graph, &placed, current);
    assert!(!unplaced_neighbors.is_empty());
    position = (0, 1);
    current = unplaced_neighbors[0];
    grid.insert(position, current);
    placed.insert(current);

    position = (1, 0); // Place the third corner piece at (1, 0)
    current = unplaced_neighbors[1];
    grid.insert(position, current);
    placed.insert(current);

    loop {
        let unplaced_neighbors = find_unplaced_neighbors(&graph, &placed, current);

        if unplaced_neighbors.is_empty() {
            break;
        }

        if unplaced_neighbors.len() == 1 {
            grid.insert((position.0, position.1 + 1), unplaced_neighbors[0]);
            placed.insert(unplaced_neighbors[0]);
        } else {
            assert!(unplaced_neighbors.len() == 2);

            // We're constrained on which one goes below the current position and the other goes to the right.
            let other_neighbor = grid.get(&(position.0 - 1, position.1 + 1)).unwrap();
            let other_neighbor_neighbors = graph.get(other_neighbor).unwrap();
            if other_neighbor_neighbors.contains(&unplaced_neighbors[0]) {
                grid.insert((position.0, position.1 + 1), unplaced_neighbors[0]);
                placed.insert(unplaced_neighbors[0]);
                grid.insert((position.0 + 1, position.1), unplaced_neighbors[1]);
                placed.insert(unplaced_neighbors[1]);
            } else {
                grid.insert((position.0, position.1 + 1), unplaced_neighbors[1]);
                placed.insert(unplaced_neighbors[1]);
                grid.insert((position.0 + 1, position.1), unplaced_neighbors[0]);
                placed.insert(unplaced_neighbors[0]);
            }
        }

        position = (position.0 + 1, position.1);
        if let Some(&new_current) = grid.get(&(position.0, position.1)) {
            current = new_current;
        } else {
            position = (0, position.1 + 1);
            current = grid.get(&(position.0, position.1)).copied().unwrap();
        }
    }

    if let Some(position_2026) = validate_grid(&grid) {
        return position_2026;
    }

    let rotated = rotate_90(&grid);
    if let Some(position_2026) = validate_grid(&rotated) {
        return position_2026;
    }

    let rotated_180 = rotate_90(&rotated);
    if let Some(position_2026) = validate_grid(&rotated_180) {
        return position_2026;
    }

    let rotated_270 = rotate_90(&rotated_180);
    if let Some(position_2026) = validate_grid(&rotated_270) {
        return position_2026;
    }

    let flipped = flip_x(&grid);
    if let Some(position_2026) = validate_grid(&flipped) {
        return position_2026;
    }

    let rotated = rotate_90(&flipped);
    if let Some(position_2026) = validate_grid(&rotated) {
        return position_2026;
    }

    let rotated_180 = rotate_90(&rotated);
    if let Some(position_2026) = validate_grid(&rotated_180) {
        return position_2026;
    }

    let rotated_270 = rotate_90(&rotated_180);
    if let Some(position_2026) = validate_grid(&rotated_270) {
        return position_2026;
    }

    panic!("2026 not found in the grid");
}

fn build_graph(contents: &str) -> HashMap<i64, HashSet<i64>> {
    let mut graph = HashMap::new();
    for line in contents.lines() {
        let mut parts = line.split('-');
        if let Some(a) = parts.next()
            && let Ok(a) = a.parse::<i64>()
            && let Some(b) = parts.next()
        {
            let b = b
                .split(',')
                .filter_map(|x| x.parse::<i64>().ok())
                .collect::<Vec<_>>();
            for &b_val in &b {
                graph.entry(b_val).or_insert_with(HashSet::new).insert(a);
            }
            graph.entry(a).or_insert_with(HashSet::new).extend(b);
        }
    }
    graph
}

fn find_corner(graph: &HashMap<i64, HashSet<i64>>) -> i64 {
    graph
        .iter()
        .filter_map(|(k, v)| if v.len() == 2 { Some(*k) } else { None })
        .next()
        .unwrap()
}

fn find_unplaced_neighbors(
    graph: &HashMap<i64, HashSet<i64>>,
    placed: &HashSet<i64>,
    current: i64,
) -> Vec<i64> {
    graph
        .get(&current)
        .unwrap()
        .iter()
        .filter(|&&neighbor| !placed.contains(&neighbor))
        .copied()
        .collect()
}

fn check_grid(grid: &HashMap<(i64, i64), i64>, expected: &HashMap<(i64, i64), i64>) -> bool {
    for (&pos, &value) in expected.iter() {
        if grid.get(&pos) != Some(&value) {
            return false;
        }
    }
    true
}

fn find_position(grid: &HashMap<(i64, i64), i64>, value: i64) -> Option<(i64, i64)> {
    for (&pos, &v) in grid.iter() {
        if v == value {
            return Some(pos);
        }
    }
    None
}

fn flip_x(grid: &HashMap<(i64, i64), i64>) -> HashMap<(i64, i64), i64> {
    let mut flipped = HashMap::new();
    for (&(x, y), &value) in grid.iter() {
        flipped.insert((-x, y), value);
    }
    flipped
}

fn rotate_90(grid: &HashMap<(i64, i64), i64>) -> HashMap<(i64, i64), i64> {
    let mut rotated = HashMap::new();
    for (&(x, y), &value) in grid.iter() {
        rotated.insert((-y, x), value);
    }
    rotated
}

fn validate_grid(grid: &HashMap<(i64, i64), i64>) -> Option<(i64, i64)> {
    let one_location = find_position(grid, 1).unwrap();
    let translation = (47 - one_location.0, 30 - one_location.1);

    let expected_one = (47 - translation.0, 30 - translation.1);
    let expected_two = (29 - translation.0, 59 - translation.1);
    let expected_three = (56 - translation.0, 35 - translation.1);

    let expected = HashMap::from([(expected_one, 1), (expected_two, 2), (expected_three, 3)]);
    if check_grid(grid, &expected) {
        let position_2026 = find_position(grid, 2026).unwrap();
        return Some((
            position_2026.0 + translation.0,
            position_2026.1 + translation.1,
        ));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let lines = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

        assert_eq!(part1(&lines.join("\n")), 6);
    }
}
