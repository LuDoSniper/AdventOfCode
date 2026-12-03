use std::fs::read_to_string;

use indexmap::IndexMap;

fn compute_distance(instructions: &String) -> i32 {
    let mut cursor = 0;
    let mut moves = 0;
    let mut current = 0;
    while cursor < instructions.len() {
        let waypoints = ["r", "o", "y", "g", "b", "v"];
        match instructions.chars().nth(cursor) {
            Some(target) => match waypoints.iter().position(|&x| x == target.to_string()) {
                Some(ti) => {
                    let mut distance = ti as i32 - current;

                    if distance <= 0 {
                        distance += waypoints.len() as i32;
                    }

                    moves += distance;
                    current = ti as i32;

                    cursor += 1;
                }
                None => {
                    println!("Unknown waypoint '{}' at position {}", target, cursor);
                    break;
                }
            },
            None => {
                println!("Unknown instruction at position {}", cursor);
                break;
            }
        }
    }
    moves
}

fn rearange_path(instructions: &String) -> String {
    let mut waypoints_distribution =
        IndexMap::from([("r", 0), ("v", 0), ("b", 0), ("g", 0), ("y", 0), ("o", 0)]);

    let mut cursor = 0;
    while cursor < instructions.len() {
        match instructions.chars().nth(cursor) {
            Some(char) => {
                if !waypoints_distribution.contains_key(&char.to_string().as_str()) {
                    println!("Unknown waypoint '{}' at position {}", char, cursor);
                } else {
                    *waypoints_distribution
                        .get_mut(char.to_string().as_str())
                        .unwrap() += 1; // Le unwrap ne devrait pas poser de problème (insh'allah)
                }
                cursor += 1;
            }
            None => {
                println!("Unknown instruction at position {}", cursor);
                break;
            }
        }
    }
    println!(
        "DEBUG waypoints_distribution : {:?}",
        waypoints_distribution
    );

    let mut new_path = String::new();
    for (waypoint, count) in &waypoints_distribution {
        if *count > 0 {
            for _ in 0..*count {
                new_path.push_str(waypoint);
            }
        }
    }
    new_path
}

fn main() {
    match read_to_string("src/data.txt") {
        Ok(instructions) => {
            let new_path = rearange_path(&instructions);

            let distance = compute_distance(&new_path);
            println!("Total distance: {}", distance);
        }
        Err(e) => println!("Error reading file: {}", e),
    }
}
