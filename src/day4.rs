pub fn day4_part1(input_lines: &[String]) -> i64 {
    return input_lines
    .iter()
        .map(|line|shortest_sequence_length(line))
        .sum();
}

pub fn day4_part2(input_lines: &[String]) -> i64 {
    return shortest_sequence_length(
        &input_lines
        .join("")
    );
}

fn shortest_sequence_length(line: &str) -> i64 {
    for sequence_length in 1..line.len() {
        if has_sequence_of_length(line, sequence_length) {
            return sequence_length.try_into().unwrap();
        }
    }
    return line.len().try_into().unwrap();
}

fn has_sequence_of_length(barcode: &str, sequence_length: usize) -> bool {
    if sequence_length == 0 {
        return false;
    }

    let characters: Vec<char> = barcode.chars().collect();

    for position_in_sequence in 0..sequence_length.min(characters.len()) {
        let mut known_character = None;

        for character_index in (position_in_sequence..characters.len())
            .step_by(sequence_length)
        {
            let character = characters[character_index];

            if character == '?' {
                continue;
            }

            if let Some(expected_character) = known_character {
                if character != expected_character {
                    return false;
                }
            } else {
                known_character = Some(character);
            }
        }
    }

    true
}
