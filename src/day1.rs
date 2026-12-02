use std::collections::HashMap;

fn get_number_occurances(input_lines: &[String]) -> Vec<(i64, usize, usize)> {
    let input_numbers: Result<Vec<i64>, _> =        input_lines
        .iter()
        .map(|line| line.parse::<i64>())
        .collect();

    let numbers = input_numbers.expect("Couldn't parse lines as ints (i64)");
    
    let mut counts: HashMap<i64, (usize, usize)> = HashMap::new();

    for (index, &num) in numbers.iter().enumerate() {
        let entry = counts.entry(num).or_insert((0, index));
        entry.0 += 1;
    }

    let mut entries: Vec<(i64, usize, usize)> = counts
        .into_iter()
        .map(|(num, (count, first_seen))| (num, count, first_seen))
        .collect();

    entries.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then_with(|| a.2.cmp(&b.2))
    });

    return entries;
}

pub fn day1_part1(input_lines: &[String]) -> i64 {
    let entries = get_number_occurances(input_lines);

    entries
        .iter()
        .take(3)
        .map(|&(num, _, _)| num)
        .product()
}

pub fn day1_part2(input_lines: &[String]) -> i64 {
    let entries = get_number_occurances(input_lines);

    let last_three: &[(i64, usize, usize)] = &entries[entries.len().saturating_sub(3)..];

    last_three
        .iter()
        .map(|&(num, _, _)| num)
        .product()
}