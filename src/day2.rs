const WAYPOINTS: &str = "roygbv";

pub fn day2_part1(input: &str) -> i64 {
    

    let mut distance_covered: usize = 0;

    for ch in input.chars() {
        let current_wp_index: usize = distance_covered % 6;
        let next_wp_index = WAYPOINTS.find(ch).unwrap();
        let current_waypoint = &WAYPOINTS.chars().nth(current_wp_index).unwrap();

        let distance_to_cover = if next_wp_index.le(&current_wp_index) {
            6 - current_wp_index.abs_diff(next_wp_index)
        } else {
            current_wp_index.abs_diff(next_wp_index)
        };

        distance_covered += distance_to_cover;

        println!("{ch} - Curent waypoint {current_waypoint} - Distance to cover {distance_to_cover}");
    }

    return distance_covered.try_into().unwrap();
}

pub fn day2_part2(input: &str) -> i64 {
    let waypoints_for_distance = "rvbgyo";
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by(|&a, &b| {
        waypoints_for_distance.find(a).unwrap().cmp(&waypoints_for_distance.find(b).unwrap())
    });
    let sorted: String = chars.into_iter().collect();

    return day2_part1(sorted.as_str());
}