use std::collections::{HashMap, VecDeque};
use std::ops::{Add, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    fn avg(self, other: Self) -> Self {
        Self {
            x: (self.x + other.x) / 2,
            y: (self.y + other.y) / 2,
        }
    }

    fn swap(self, swap: bool) -> Self {
        if swap {
            Self { x: self.y, y: self.x }
        } else {
            self
        }
    }

    fn flip(self, flip_x: bool, flip_y: bool) -> Self {
        Self {
            x: if flip_x { -self.x } else { self.x },
            y: if flip_y { -self.y } else { self.y },
        }
    }
}

impl Add for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

#[derive(Debug, Clone)]
enum Instruction {
    At(Point),
    Between(String, String),
    Offset(String, Point),
}

impl Instruction {
    fn get_point(&self) -> Point {
        match self {
            Instruction::At(point) => *point,
            _ => panic!("Expected resolved Instruction::At, found {:?}", self),
        }
    }
}

fn parse_point(s: &str) -> Point {
    let (x_str, y_str) = s.split_once(',').expect("Invalid point format");
    Point::new(
        x_str.trim().parse().expect("Invalid x coordinate"),
        y_str.trim().parse().expect("Invalid y coordinate"),
    )
}

fn parse_line(line: &str) -> (String, Instruction) {
    let (loc, rest) = line.split_once(" is ").expect("Missing ' is '");
    let instruction = if let Some(coords) = rest.strip_prefix("at ") {
        Instruction::At(parse_point(coords))
    } else if let Some(between) = rest.strip_prefix("between ") {
        let (a, b) = between.split_once(" and ").expect("Missing ' and '");
        Instruction::Between(a.to_string(), b.to_string())
    } else if let Some((coords, base)) = rest.split_once(" from ") {
        Instruction::Offset(base.to_string(), parse_point(coords))
    } else {
        panic!("Unknown instruction format: {}", rest);
    };

    (loc.to_string(), instruction)
}

fn resolve(
    mut cache: HashMap<String, Instruction>,
    mut to_resolve: VecDeque<String>,
    mut stack: Vec<String>,
    mut ttl: usize,
) -> HashMap<String, Instruction> {
    loop {
        if ttl == 0 {
            panic!("end");
        }
        ttl -= 1;

        match to_resolve.pop_front() {
            None => match stack.pop() {
                None => return cache,
                Some(frame) => {
                    let this_point = match &cache[&frame] {
                        Instruction::At(point) => {
                            println!("didn't need to check {frame}");
                            *point
                        }
                        Instruction::Between(a, b) => {
                            cache[a].get_point().avg(cache[b].get_point())
                        }
                        Instruction::Offset(base, offset) => {
                            cache[base].get_point() + *offset
                        }
                    };
                    cache.insert(frame, Instruction::At(this_point));
                }
            },
            Some(next) => match &cache[&next] {
                Instruction::At(_) => {} // already resolved
                Instruction::Between(a, b) => {
                    to_resolve.push_back(a.clone());
                    to_resolve.push_back(b.clone());
                    stack.push(next);
                }
                Instruction::Offset(base, _) => {
                    to_resolve.push_back(base.clone());
                    stack.push(next);
                }
            },
        }
    }
}

fn main() {
}


pub fn day7_part1(input_lines: &[String]) -> i64 {
    let instructions: HashMap<String, Instruction> = input_lines.into_iter().map(|l| parse_line).collect();

    let mut queue = VecDeque::new();
    queue.push_back("SHOVEL".to_string());

    let final_map = resolve(instructions, queue, Vec::new(), 1699);

    for (k, v) in &final_map {
        println!("{k} -> {v:?}");
    }

    let result1 = final_map["SHOVEL"].get_point();
    println!("{result1:?}");
    return 0;
}


fn resolve_all(mut cache: HashMap<String, Instruction>, mut ttl: usize) -> HashMap<String, Point> {
    let keys: Vec<String> = cache.keys().cloned().collect();

    for start_key in keys {
        let mut to_resolve = VecDeque::new();
        let mut stack = Vec::new();
        to_resolve.push_back(start_key);

        while ttl > 0 {
            ttl -= 1;
            match to_resolve.pop_front() {
                None => match stack.pop() {
                    None => break,
                    Some(frame) => {
                        let resolved = match &cache[&frame] {
                            Instruction::At(p) => Some(*p),
                            Instruction::Between(a, b) => {
                                match (
                                    cache.get(a).and_then(|i| i.get_point()),
                                    cache.get(b).and_then(|i| i.get_point()),
                                ) {
                                    (Some(pa), Some(pb)) => Some(pa.avg(pb)),
                                    _ => None,
                                }
                            }
                            Instruction::Offset(base, offset) => cache
                                .get(base)
                                .and_then(|i| i.get_point())
                                .map(|pb| pb + *offset),
                        };

                        if let Some(pt) = resolved {
                            cache.insert(frame, Instruction::At(pt));
                        }
                    }
                },
                Some(next) => match cache.get(&next) {
                    None | Some(Instruction::At(_)) => {}
                    Some(Instruction::Between(a, b)) => {
                        to_resolve.push_back(a.clone());
                        to_resolve.push_back(b.clone());
                        stack.push(next);
                    }
                    Some(Instruction::Offset(base, _)) => {
                        to_resolve.push_back(base.clone());
                        stack.push(next);
                    }
                },
            }
        }
    }

    cache
        .into_iter()
        .filter_map(|(k, v)| v.get_point().map(|p| (k, p)))
        .collect()
}

/// Resolves all points and returns the coordinate of the point at the centre of an X.
fn find_x_center(instructions: HashMap<String, Instruction>) -> Option<Point> {
    let points = resolve_all(instructions, 10_000);
    if points.is_empty() {
        return None;
    }

    let min_x = points.values().map(|p| p.x).min().unwrap();
    let max_x = points.values().map(|p| p.x).max().unwrap();
    let min_y = points.values().map(|p| p.y).min().unwrap();
    let max_y = points.values().map(|p| p.y).max().unwrap();

    let span_x = (max_x - min_x).max(1) as f64;
    let span_y = (max_y - min_y).max(1) as f64;
    let mid_tolerance = (span_x.powi(2) + span_y.powi(2)).sqrt() * 0.10;

    let pts_vec: Vec<&Point> = points.values().collect();
    let mut best_candidate: Option<(Point, f64)> = None;

    for (c_idx, &&c_pt) in pts_vec.iter().enumerate() {
        let mut diagonals: Vec<(f64, f64)> = Vec::new();

        for i in 0..pts_vec.len() {
            if i == c_idx {
                continue;
            }
            for j in (i + 1)..pts_vec.len() {
                if j == c_idx {
                    continue;
                }

                let p1 = *pts_vec[i];
                let p2 = *pts_vec[j];

                let mid_x = (p1.x + p2.x) as f64 / 2.0;
                let mid_y = (p1.y + p2.y) as f64 / 2.0;
                let dist_to_mid = ((c_pt.x as f64 - mid_x).powi(2)
                    + (c_pt.y as f64 - mid_y).powi(2))
                .sqrt();

                if dist_to_mid <= mid_tolerance {
                    let dx = (p2.x - p1.x) as f64;
                    let dy = (p2.y - p1.y) as f64;
                    let len = (dx * dx + dy * dy).sqrt();
                    if len > 0.0 {
                        diagonals.push((dx / len, dy / len));
                    }
                }
            }
        }

        let mut max_cross_score = 0.0f64;
        for d1 in 0..diagonals.len() {
            for d2 in (d1 + 1)..diagonals.len() {
                let (ux, uy) = diagonals[d1];
                let (vx, vy) = diagonals[d2];
                let cross_sin = (ux * vy - uy * vx).abs();
                if cross_sin > max_cross_score {
                    max_cross_score = cross_sin;
                }
            }
        }

        if max_cross_score > 0.5 {
            match best_candidate {
                None => best_candidate = Some((c_pt, max_cross_score)),
                Some((_, best_score)) if max_cross_score > best_score => {
                    best_candidate = Some((c_pt, max_cross_score))
                }
                _ => {}
            }
        }
    }

    best_candidate.map(|(pt, _)| pt).or_else(|| {
        let avg_x = pts_vec.iter().map(|p| p.x as f64).sum::<f64>() / pts_vec.len() as f64;
        let avg_y = pts_vec.iter().map(|p| p.y as f64).sum::<f64>() / pts_vec.len() as f64;

        pts_vec
            .into_iter()
            .min_by(|a, b| {
                let da = (a.x as f64 - avg_x).powi(2) + (a.y as f64 - avg_y).powi(2);
                let db = (b.x as f64 - avg_x).powi(2) + (b.y as f64 - avg_y).powi(2);
                da.partial_cmp(&db).unwrap()
            })
            .copied()
    })
}


pub fn day7_part2(input_lines: &[String]) -> i64 {
    let instructions: HashMap<String, Vec<Instruction>> = input_lines.into_iter().map(|l| parse_line).collect();

    let mut queue = VecDeque::new();
    queue.push_back("SHOVEL".to_string());

    let final_map = resolve(instructions, queue, Vec::new(), 1699);

    for (k, v) in &final_map {
        println!("{k} -> {v:?}");
    }

    if let Some(center) = find_x_center(instructions) {
        println!("{},{}", center.x, center.y);
    }
    return 0;
}