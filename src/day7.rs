use std::{collections::{HashMap}};

#[derive(Debug, PartialEq, Eq)]
enum Instruction {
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
    fn name(&self) -> &str {
        match self {
            Instruction::At { name, .. }
            | Instruction::OffsetFrom { name, .. }
            | Instruction::Between { name, .. } => name,
        }
    }
}


pub fn day7_part1(input_lines: &[String]) -> &str {
    let instructions  = input_lines
        .iter()
        .map(parse);

    // Location to instruction
    let mut locations: HashMap<String, Instruction> = HashMap::new();

    for i in instructions {
        locations.insert(i.name().to_owned(), i);
    }


    // let resolved_locations = resolve_locations(instructions).unwrap();

    // let resolved_shovel = *resolved_locations.get("SHOVEL").unwrap();

    // return format!("{},{}", resolved_shovel.0, resolved_shovel.1);

    return "";
}

fn parse(line: &String) -> crate::day7::Instruction {
    let (name, desc) = line
            .split_once(" is ").unwrap();
    return match desc.chars().next().unwrap() {
        '+' | '-' => parse_offset_from_instruction(name, desc),
        'b' => parse_between_instruction(name, desc),
        'a' => parse_at_instruction(name, desc),
        _ => Instruction::At { name: "0".to_owned(), x: 0, y: 0 }
    }
}

fn parse_offset_from_instruction(name: &str, desc: &str) -> crate::day7::Instruction {
    let (points_str, from_location) = desc.split_once(" from ").unwrap();
    let (x, y) = points_str.split_once(",").unwrap();
    return Instruction::OffsetFrom {
        name: name.to_owned(),
        dx: x.parse().unwrap(),
        dy: y.parse().unwrap(),
        reference: from_location.to_owned()
    }
}

fn parse_between_instruction(name: &str, desc: &str) -> crate::day7::Instruction {
    let (location_a, location_b) = desc.split_once(" and ").unwrap();
    return Instruction::Between {
        name: name.to_owned(),
        first: location_a.to_owned(),
        second: location_b.to_owned()
    };
}

fn parse_at_instruction(name: &str, desc: &str) -> crate::day7::Instruction {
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