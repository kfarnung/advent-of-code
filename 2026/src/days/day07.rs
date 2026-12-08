use std::collections::HashMap;

pub fn part1(contents: &str) -> (i64, i64) {
    find_point(contents, "SHOVEL")
}

pub fn part2(contents: &str) -> (i64, i64) {
    find_point(contents, "X")
}

fn find_point(contents: &str, name: &str) -> (i64, i64) {
    let instructions = parse_instructions(contents);
    let mut rows = get_rows(&instructions);
    let rows_len = rows.len();

    for i in 0..rows_len {
        let r1 = &rows[i].clone();
        let column = r1
            .iter()
            .find(|(k, v)| *k != "x" && *k != "y" && **v != 0.)
            .unwrap()
            .0;
        let r1_val = r1[column];
        for (j, r2) in rows.iter_mut().enumerate() {
            if i == j {
                continue;
            }

            if let Some(&r2_val) = r2.get(column) {
                let scalar = r2_val / r1_val;
                for (k, v) in r1 {
                    *r2.entry(k.clone()).or_insert(0.) -= *v * scalar;
                }
            }
        }
    }

    let shovel_row = rows
        .iter()
        .find(|r| r.get(name).unwrap_or(&0.) != &0.)
        .unwrap();
    (
        (shovel_row["x"] / shovel_row[name]) as i64,
        (shovel_row["y"] / shovel_row[name]) as i64,
    )
}

#[derive(Debug)]
enum Instruction {
    At {
        name: String,
        x: f64,
        y: f64,
    },
    Offset {
        name: String,
        dx: f64,
        dy: f64,
        from: String,
    },
    Between {
        name: String,
        first: String,
        second: String,
    },
}

fn parse_instructions(contents: &str) -> Vec<Instruction> {
    contents
        .lines()
        .map(|line| {
            if let Some((name, rest)) = line.split_once(" is at ") {
                let (x, y) = rest.split_once(',').unwrap();
                Instruction::At {
                    name: name.to_string(),
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                }
            } else if let Some((name, rest)) = line.split_once(" is between ") {
                let (first, second) = rest.split_once(" and ").unwrap();
                Instruction::Between {
                    name: name.to_string(),
                    first: first.to_string(),
                    second: second.to_string(),
                }
            } else if let Some((name, rest)) = line.split_once(" is ") {
                let (dx, rest) = rest.split_once(',').unwrap();
                let (dy, from) = rest.split_once(" from ").unwrap();
                Instruction::Offset {
                    name: name.to_string(),
                    dx: dx.parse().unwrap(),
                    dy: dy.parse().unwrap(),
                    from: from.to_string(),
                }
            } else {
                panic!("Invalid instruction: {}", line);
            }
        })
        .collect()
}

fn get_rows(instructions: &Vec<Instruction>) -> Vec<HashMap<String, f64>> {
    let mut rows = Vec::new();

    for instruction in instructions {
        match instruction {
            Instruction::At { name, x, y } => {
                rows.push(HashMap::from([
                    (name.clone(), 1.),
                    ("x".to_string(), *x),
                    ("y".to_string(), *y),
                ]));
            }
            Instruction::Offset { name, from, dx, dy } => {
                rows.push(HashMap::from([
                    (name.clone(), 1.),
                    (from.to_string(), -1.),
                    ("x".to_string(), *dx),
                    ("y".to_string(), *dy),
                ]));
            }
            Instruction::Between {
                name,
                first,
                second,
            } => {
                rows.push(HashMap::from([
                    (name.clone(), 2.),
                    (first.to_string(), -1.),
                    (second.to_string(), -1.),
                    ("x".to_string(), 0.),
                    ("y".to_string(), 0.),
                ]));
            }
        }
    }

    rows.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let lines = [
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ];

        assert_eq!(part1(&lines.join("\n")), (10185, 13797));
    }
}
