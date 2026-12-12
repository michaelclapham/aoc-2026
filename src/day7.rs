use std::collections::HashMap;
use std::ops::Add;

use z3::ast::{Int, Real};
use z3::{SatResult, Solver};

pub fn day7_part1(input_lines: &[String]) -> String {
    return parse_and_solve(input_lines, "SHOVEL");
}

pub fn day7_part2(input_lines: &[String]) -> String {
    return parse_and_solve(input_lines, "X");
}

fn get_or_insert<'a>(
    constants: &'a mut HashMap<String, (Real, Real)>,
    name: &str,
) -> &'a (Real, Real) {
    constants.entry(name.to_string()).or_insert_with(|| {
        (
            Real::fresh_const(&format!("{name}_x")),
            Real::fresh_const(&format!("{name}_y")),
        )
    })
}

fn parse_and_solve(input_lines: &[String], location: &str) -> String {
    let solver = Solver::new();
    let mut constants: HashMap<String, (Real, Real)> = HashMap::new();

    for line in input_lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        match parse(line) {
            Instruction::Unknown => {
                eprintln!("Unknown instruction: {line}");
            }
            Instruction::At { name, x, y } => {
                let (at_x, at_y) = get_or_insert(&mut constants, &name);
                solver.assert(at_x.eq(Real::from_int(&Int::from_i64(x))));
                solver.assert(at_y.eq(Real::from_int(&Int::from_i64(y))));
            }
            Instruction::OffsetFrom { name, dx, dy, reference } => {
                let (from_x, from_y) = get_or_insert(&mut constants, &name).clone();
                let (to_x, to_y) = get_or_insert(&mut constants, &reference).clone();
                solver.assert(from_x.eq(to_x.add(Real::from_int(&Int::from_i64(dx)))));
                solver.assert(from_y.eq(to_y.add(Real::from_int(&Int::from_i64(dy)))));
            }
            Instruction::Between { name, first, second } => {
                let (mid_x, mid_y) = get_or_insert(&mut constants, &name).clone();
                let (fx, fy) = get_or_insert(&mut constants, &first).clone();
                let (sx, sy) = get_or_insert(&mut constants, &second).clone();

                // Exact midpoint constraint (avoids Euclidean integer division truncation)
                solver.assert((mid_x * Real::from_int(&Int::from_i64(2))).eq(fx + sx));
                solver.assert((mid_y * Real::from_int(&Int::from_i64(2))).eq(fy + sy));
            }
        }
    }

    let Some((result_x, result_y)) = constants.get(location) else {
        return format!("Location '{location}' not found in input");
    };

    if solver.check() == SatResult::Sat {
        if let Some(model) = solver.get_model() {
            if let (Some(x), Some(y)) = (
                model.eval(result_x, true),
                model.eval(result_y, true),
            ) {
                return format!("{x},{y}");
            }
        }
    }

    "No solution found".to_string()
}

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
    Unknown,
    At {
        name: String,
        x: i64,
        y: i64,
    },
    OffsetFrom {
        name: String,
        dx: i64,
        dy: i64,
        reference: String,
    },
    Between {
        name: String,
        first: String,
        second: String,
    },
}

impl Instruction {
    fn name(&self) -> String {
        match &self {
            Instruction::Unknown => "unknown".to_owned(),
            Instruction::At { name, x: _, y: _ } => name.to_owned(),
            Instruction::OffsetFrom { name, dx: _, dy: _, reference: _ } => name.to_owned(),
            Instruction::Between { name, first: _, second: _ } => name.to_owned(),
        }
    }
}

fn parse(line: &str) -> Instruction {
    let Some((name, desc)) = line.split_once(" is ") else {
        return Instruction::Unknown;
    };
    let desc = desc.trim();

    match desc.chars().next() {
        Some('+' | '-') => parse_offset_from_instruction(name.trim(), desc),
        Some('b') => parse_between_instruction(name.trim(), desc),
        Some('a') => parse_at_instruction(name.trim(), desc),
        _ => Instruction::Unknown,
    }
}

fn parse_offset_from_instruction(name: &str, desc: &str) -> Instruction {
    let (points_str, from_location) = desc.split_once(" from ").unwrap();
    let (x, y) = points_str.split_once(",").unwrap();
    return Instruction::OffsetFrom {
        name: name.to_owned(),
        dx: x.trim().parse().unwrap(),
        dy: y.trim().parse().unwrap(),
        reference: from_location.to_owned()
    }
}

fn parse_between_instruction(name: &str, desc: &str) -> Instruction {
    let locations = desc.strip_prefix("between ").unwrap().trim();
    let (first, second) = locations.split_once(" and ").unwrap();

    Instruction::Between {
        name: name.to_owned(),
        first: first.trim().to_owned(),
        second: second.trim().to_owned(),
    }
}

fn parse_at_instruction(name: &str, desc: &str) -> Instruction {
    let coordinates = desc.strip_prefix("at ").unwrap().trim();
    let (x_str, y_str) = coordinates.split_once(',').unwrap();

    Instruction::At {
        name: name.to_owned(),
        x: x_str.trim().parse().unwrap(),
        y: y_str.trim().parse().unwrap(),
    }
}
