
pub fn day11_part1(input_lines: &[String]) -> i64 {
    let mut accumulator = 2026;
    for line in input_lines {
        println!("line: {}", line);
        let after_equals = &line[6..];
        let (op_str, condition_str) = after_equals.split_once(" if ")
            .unwrap_or((after_equals, ""));
        if eval_condition_string(condition_str, accumulator).unwrap_or(true) {
            accumulator = eval_operation_string(op_str, accumulator).unwrap_or(accumulator);
        }
        println!("op_str: {}, condition_str: {}", op_str, condition_str);
    }
    return accumulator;
}

fn eval_condition_string(condition: &str, acc: i64) -> Option<bool> {
    let operand_index = condition.find(['>', '<'])?;
    let operand = condition.as_bytes()[operand_index] as char;
    let rhs: i64 = condition.split_at(operand_index+1).1.trim().parse().ok()?;
    match operand {
        '<' => Some(acc < rhs),
        '>' => Some(acc > rhs),
        _ => None,
    }
}

fn eval_operation_string(op_str: &str, acc: i64) -> Option<i64> {
    let mut parts = op_str.split_whitespace();
    let lhs = parts.next()?;
    let op_str = parts.next()?;
    let op_sign = match op_str {
        "+" => 1,
        "-" => -1,
        other => {
            println!("unexpected operand: {}", other);
            1
        }
    };
    let rhs = parts.next()?;
    if lhs == "acc" {
        Some(acc + (op_sign * rhs.parse::<i64>().unwrap()))
    } else if rhs == "acc" {
        Some(lhs.parse::<i64>().unwrap() + (op_sign * acc))
    } else {
        println!("Neither left or right is set to acc {}", op_str);
        None
    }
}