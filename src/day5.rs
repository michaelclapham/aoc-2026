use std::{collections::BTreeSet};

pub fn day5_part1(input: &str) -> i64 {
    let instructions: Vec<String> = input
        .split(" ")
        .map(str::to_owned)
        .collect();

    println!("There are {} instructions", instructions.len());

    let mut unique_outputs: BTreeSet<i64> = BTreeSet::new();

    for first_instruction in &instructions {
        let first_level_result = compute(0, first_instruction);
        unique_outputs.insert(first_level_result);
        println!("I:: {} = {}", first_instruction, first_level_result);
        for second_instruction in &instructions {
            let second_level_result = compute(first_level_result, second_instruction);
            unique_outputs.insert(second_level_result);
            println!("I:: {} {} = {}", first_instruction, second_instruction, second_level_result);
            for third_instruction in &instructions {
                let third_result = compute(second_level_result, third_instruction);
                unique_outputs.insert(
                    third_result,
                );
                println!("I:: {} {}, {} = {}", first_instruction, second_instruction, third_instruction, third_result);
            }
        }
    }

    return unique_outputs.iter().sum();
}

fn compute_outputs_recursive(
    instructions: &[String],
    acc: i64,
    visited: &mut BTreeSet<i64>,
) {
    if !visited.insert(acc) {
        return;
    }

    for instruction in instructions {
        let computed_result = compute(acc, instruction);

        // If next accumulator would be over 4 digits, keep the number th esame
        let next_acc = if computed_result > 9999 {
            acc
        } else {
            computed_result
        };

        compute_outputs_recursive(instructions, next_acc, visited);
    }
}

pub fn day5_part2(input: &str) -> i64 {
    let instructions: Vec<String> = input
        .split_whitespace()
        .map(str::to_owned)
        .collect();

    println!("There are {} instructions", instructions.len());

    let mut unique_outputs = BTreeSet::new();
    compute_outputs_recursive(&instructions, 0, &mut unique_outputs);

    unique_outputs.iter().sum()
}


fn compute(acc: i64, instructon: &str) -> i64 {
    match instructon {
        "[/3]" => acc / 3,
        "[7]" => (acc * 10) + 7,
        "[*9]" => acc * 9,
        "[0->1]" => acc.to_string().replace("0", "1").parse().unwrap(),
        "[9]" => (acc * 10) + 9,
        "[*6]" => acc * 6,
        "[bksp]" => acc / 10,
        "[1->9]" => acc.to_string().replace("1", "9").parse().unwrap(),
        "[oct]" => format!("{:o}", acc).parse().unwrap(),
        _ => acc,
    }
}