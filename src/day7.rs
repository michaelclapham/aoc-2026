use std::collections::HashMap;
use std::ops::Add;

use z3::ast::{Ast, Int, Real};
use z3::{Config, Context, SatResult, Solver};

pub fn day7_part1(input_lines: &[String]) -> String {
    return parse_and_solve(input_lines, "SHOVEL");
}

pub fn day7_part2(input_lines: &[String]) -> String {
    return parse_and_solve(input_lines, "X");
}

fn parse_and_solve(input_lines: &[String], location: &str) -> String {
    let solver = Solver::new();

    let instructions: Vec<Instruction> = input_lines
        .iter()
        .map(|line| parse(line))
        .collect();

    let mut constants: HashMap<String, (Int, Int)> = HashMap::new();
    instructions
        .iter()
        .for_each(|instruction| {
            match instruction {
                Instruction::Unknown => println!("Unknown instructon"),
                Instruction::At { name, x, y } => {
                    let pair = (
                        Int::fresh_const(&format!("{name}_x")),
                        Int::fresh_const(&format!("{name}_y")),
                    );
                    constants.insert(name.to_string(), pair);
                },
                Instruction::OffsetFrom { name, dx, dy, reference } => {
                    let pair = (
                        Int::fresh_const(&format!("{name}_x")),
                        Int::fresh_const(&format!("{name}_y")),
                    );
                    constants.insert(name.to_string(), pair);
                    let pair2 = (
                        Int::fresh_const(&format!("{reference}_x")),
                        Int::fresh_const(&format!("{reference}_y")),
                    );
                    constants.insert(reference.to_string(), pair2);
                },
                Instruction::Between { name, first, second } => {
                    let pair = (
                        Int::fresh_const(&format!("{name}_x")),
                        Int::fresh_const(&format!("{name}_y")),
                    );
                    constants.insert(name.to_string(), pair);
                    let pair2 = (
                        Int::fresh_const(&format!("{first}_x")),
                        Int::fresh_const(&format!("{first}_y")),
                    );
                    constants.insert(first.to_string(), pair2);
                    let pair3 = (
                        Int::fresh_const(&format!("{second}_x")),
                        Int::fresh_const(&format!("{second}_y")),
                    );
                    constants.insert(second.to_string(), pair3);
                },
            }
        });

    for instruction in instructions {
        match instruction {
            Instruction::Unknown => println!("Unknown instruction..."),
            Instruction::At { name, x, y } => {
                solver.assert(constants.get(&name).unwrap().0.eq(x));
                solver.assert(constants.get(&name).unwrap().1.eq(y));
            },
            Instruction::OffsetFrom { name, dx, dy, reference } => {
                let current_x_var = &constants.get(&name).unwrap().0;
                let current_y_var = &constants.get(&name).unwrap().1;
                let other_x_var = &constants.get(&reference).unwrap().0;
                let other_y_var = &constants.get(&reference).unwrap().1;
                solver.assert(current_x_var.eq(other_x_var.add(dx)));
                solver.assert(current_y_var.eq(other_y_var.add(dy)));
            },
            Instruction::Between { name, first, second } => {
                let current_x_var = &constants.get(&name).unwrap().0;
                let current_y_var = &constants.get(&name).unwrap().1;
                let first_x_var = &constants.get(&first).unwrap().0;
                let first_y_var = &constants.get(&first).unwrap().1;
                let second_x_var = &constants.get(&second).unwrap().0;
                let second_y_var = &constants.get(&second).unwrap().1;
                solver.assert(current_x_var.eq(first_x_var.add(second_x_var).div(2)));
                solver.assert(current_y_var.eq(first_y_var.add(second_y_var).div(2)));
            },
        }
    }

    let tuple_to_solve = constants.get(location).unwrap();

    let solution = solver.solutions([&tuple_to_solve.0, &tuple_to_solve.1], false) 
        .map(|s| s.iter().map(Int::as_i64).map(Option::unwrap).collect::<Vec<i64>>())
        .next(); // There should only be one solution for our input 

    return match solution {
        Some(sol) => format!("{},{}", sol[0], sol[1]),
        None => format!("No solution found")
    }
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
