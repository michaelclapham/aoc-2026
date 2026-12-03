pub fn day2_part1(input_lines: &[String]) -> i64 {
    let waypoints = "roygbv";
    let input = &input_lines[0];

    let mut distance_covered: usize = 0;

    for ch in input.chars() {
        let current_wp_index: usize = distance_covered % 6;
        let next_wp_index = waypoints.find(ch).unwrap();
        let current_waypoint = &waypoints.chars().nth(current_wp_index).unwrap();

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