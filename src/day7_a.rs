use std::{collections::{BTreeMap, BTreeSet, HashMap, VecDeque}};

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


pub fn day7_part1(input_lines: &[String]) -> (i64,i64) {
    let instructions: Vec<Instruction> = input_lines
        .iter()
        .map(|line| parse(line))
        .collect();

    // Location to instruction
    let mut locations: HashMap<String, Instruction> = HashMap::new();

    for i in &instructions {
        locations.insert(i.name().to_owned(), i);
    }


    let resolved_locations = resolve_locations(&instructions).unwrap();

    let resolved_shovel = resolved_locations.get("SHOVEL");

    return (0, 0);
}

// fn traverse(current: &Instruction, locations: HashMap<String, Instruction>) -> (i64, i64) {
//     match current {
//         Instruction::At { name, x, y} => (x, y)
//         | Instruction::OffsetFrom { name, .. } =>
//         | Instruction::Between { name, .. } => name,
//     }
// }

type Point = (i64, i64);

fn resolve_locations(
    instructions: &[Instruction],
) -> Result<HashMap<String, Point>, String> {
    // Index instructions by the name they define.
    let mut instruction_by_name: HashMap<&str, usize> = HashMap::new();

    for (index, instruction) in instructions.iter().enumerate() {
        if instruction_by_name
            .insert(instruction.name(), index)
            .is_some()
        {
            return Err(format!("duplicate instruction for `{}`", instruction.name()));
        }
    }

    // For each referenced name, record which instructions depend on it.
    let mut dependents: HashMap<String, Vec<usize>> = HashMap::new();
    let mut locations = HashMap::new();
    let mut resolved = vec![false; instructions.len()];

    for (index, instruction) in instructions.iter().enumerate() {
        match instruction {
            Instruction::At { name, x, y } => {
                locations.insert(name.clone(), (*x, *y));
                resolved[index] = true;
            }
            Instruction::OffsetFrom { reference, .. } => {
                dependents
                    .entry(reference.clone())
                    .or_default()
                    .push(index);
            }
            Instruction::Between { first, second, .. } => {
                dependents.entry(first.clone()).or_default().push(index);
                dependents.entry(second.clone()).or_default().push(index);
            }
        }
    }

    // Begin BFS with locations already known from `At` instructions.
    let mut queue: VecDeque<String> = locations.keys().cloned().collect();

    while let Some(known_name) = queue.pop_front() {
        let Some(instruction_indices) = dependents.get(&known_name) else {
            continue;
        };

        for &index in instruction_indices {
            if resolved[index] {
                continue;
            }

            let (name, point) = match &instructions[index] {
                Instruction::OffsetFrom {
                    name,
                    dx,
                    dy,
                    reference,
                } => {
                    let Some(&(x, y)) = locations.get(reference) else {
                        continue;
                    };

                    (name.clone(), (x + dx, y + dy))
                }

                Instruction::Between {
                    name,
                    first,
                    second,
                } => {
                    let (Some(&(x1, y1)), Some(&(x2, y2))) =
                        (locations.get(first), locations.get(second))
                    else {
                        continue;
                    };

                    let sum_x = x1 + x2;
                    let sum_y = y1 + y2;

                    if sum_x % 2 != 0 || sum_y % 2 != 0 {
                        return Err(format!(
                            "`{name}` is between `{first}` and `{second}`, \
                             but their midpoint has fractional coordinates"
                        ));
                    }

                    (name.clone(), (sum_x / 2, sum_y / 2))
                }

                Instruction::At { .. } => continue,
            };

            locations.insert(name.clone(), point);
            resolved[index] = true;
            queue.push_back(name);
        }
    }

    // If any instruction remains unresolved, a reference may be missing
    // or the dependencies may form a cycle with no known starting location.
    let unresolved: Vec<&str> = instructions
        .iter()
        .enumerate()
        .filter(|(index, _)| !resolved[*index])
        .map(|(_, instruction)| instruction.name())
        .collect();

    if !unresolved.is_empty() {
        return Err(format!("could not resolve: {}", unresolved.join(", ")));
    }

    Ok(locations)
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