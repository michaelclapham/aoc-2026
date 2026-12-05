use std::collections::BTreeSet;

fn day5_part1(input: &str) -> i64 {
    let instructions: Vec<String> = input
        .split(" ")
        .map(str::to_owned)
        .collect();

    let mut unique_outputs: BTreeSet<i64> = BTreeSet::new();

    for first_instruction in &instructions {
        let first_level_result = compute(0, first_instruction);
        unique_outputs.insert(first_level_result);
        for second_instruction in &instructions {
            let second_level_result = compute(first_level_result, second_instruction);
            unique_outputs.insert(second_level_result);
            for third_instruction in &instructions {
                unique_outputs.insert(
                    compute(second_level_result, third_instruction),
                );
            }
        }
    }

    return unique_outputs.len().try_into().unwrap();
}

fn compute(acc: i64, instructon: &String) -> i64 {
    match instructon {
        "[/3]" => acc / 3,
        "[7]" => (acc * 10) + 7
        "[*9]" => acc * 9
        "[0->1]" => acc.to_string().replace("0", "1").parse(),
        "[9]" => 9
        "[*6]" => acc * 6,
        "[bksp]" => acc.to_string().pop().parse(),
        "[1->9]" => acc.to_string().replace("1", "9").parse(),
        "[oct]" => //
    }
}