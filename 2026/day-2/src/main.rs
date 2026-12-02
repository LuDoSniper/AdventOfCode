use std::fs::read_to_string;

fn main() {
    match read_to_string("src/data.txt") {
        Ok(instructions) => {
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
            println!("Total moves: {}", moves);
        }
        Err(e) => println!("Error reading file: {}", e),
    }
}
