use std::{env, fs, io};

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
// mod day7part1;
// mod day7part2;
mod day11;

fn read_lines(file_name: &str) -> io::Result<Vec<String>> {
    let contents = fs::read_to_string(file_name)?;
    Ok(contents
        .split('\n')
        .map(str::to_owned)
        .filter(|line| !line.is_empty())
        .collect()
    )
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);

    let day: u32 = args
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Usage: program <day> <part>"))?
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Day must be a number"))?;

    let part: u32 = args
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Usage: program <day> <part>"))?
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "Part must be a number"))?;

    let is_sample: bool = args.next().is_some_and(|arg| arg == "true");

    println!("Advent of Code. Running Day {} Part {} use sample input? = {}", day, part, is_sample);
    
    let input_folder = if is_sample {
        "sample_input"
    } else {
        "input"
    };
    let input_file = format!("{input_folder}/day{day}.txt");
    let lines = read_lines(&input_file)?;

    let result: String = match (day, part) {
        (1, 1) => day1::day1_part1(&lines).to_string(),
        (1, 2) => day1::day1_part2(&lines).to_string(),
        (2, 1) => day2::day2_part1(&lines[0]).to_string(),
        (2, 2) => day2::day2_part2(&lines[0]).to_string(),
        (3, 1) => day3::day3_part1(&lines).to_string(),
        (3, 2) => day3::day3_part2(&lines).to_string(),
        (4, 1) => day4::day4_part1(&lines).to_string(),
        (4, 2) => day4::day4_part2(&lines).to_string(),
        (5, 1) => day5::day5_part1(&lines[0]).to_string(),
        (5, 2) => day5::day5_part2(&lines[0]).to_string(),
        (6, 1) => day6::day6_part1(&lines).to_string(),
        (7, 1) => day7::day7_part1(&lines).to_string(),
        (7, 2) => day7::day7_part2(&lines).to_string(),
        (11, 1) => day11::day11_part1(&lines).to_string(),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("No solution for day {day}, part {part}"),
            ));
        }
    };

    println!("Result is: {}", result);

    Ok(())
}
