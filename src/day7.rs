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
        .map(parse)
        .collect();

    let constants: HashMap<String, (Int, Int)> = instructions
        .iter()
        .map(|instruction| {
            let name = instruction.name().to_string();
            let pair = (
                Int::fresh_const(&format!("{name}_x")),
                Int::fresh_const(&format!("{name}_y")),
            );
            (name, pair)
        })
        .collect();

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

fn parse(line: &String) -> Instruction {
    let (name, desc) = line
            .split_once(" is ").unwrap();
    return match desc.chars().next().unwrap() {
        '+' | '-' => parse_offset_from_instruction(name, desc),
        'b' => parse_between_instruction(name, desc),
        'a' => parse_at_instruction(name, desc),
        _ => Instruction::Unknown,
    }
}

fn parse_offset_from_instruction(name: &str, desc: &str) -> Instruction {
    let (points_str, from_location) = desc.split_once(" from ").unwrap();
    let (x, y) = points_str.split_once(",").unwrap();
    return Instruction::OffsetFrom {
        name: name.to_owned(),
        dx: x.parse().unwrap(),
        dy: y.parse().unwrap(),
        reference: from_location.to_owned()
    }
}

fn parse_between_instruction(name: &str, desc: &str) -> Instruction {
    let (location_a, location_b) = desc.split_once(" and ").unwrap();
    return Instruction::Between {
        name: name.to_owned(),
        first: location_a.to_owned(),
        second: location_b.to_owned()
    };
}

fn parse_at_instruction(name: &str, desc: &str) -> Instruction {
    let (x_str, y_str) = desc
        .split_once(" at ")
        .unwrap()
        .1
        .split_once(",")
        .unwrap();
    return Instruction::At {
        name: name.to_owned(),
        x: x_str.parse().unwrap(),
        y: y_str.parse().unwrap(),
    };
}