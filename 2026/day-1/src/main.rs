use std::{cmp::Reverse, collections::HashMap, fs::read_to_string, path::Path};

fn main() {
    match read_to_string(Path::new("src/data.txt")) {
        Ok(content) => {
            let mut data: Vec<i32> = Vec::new();
            for n in content.lines() {
                match n.parse::<i32>() {
                    Ok(n) => data.push(n),
                    Err(e) => println!("Unable to parse '{n}' : {e}"),
                }
            }

            let mut counts: HashMap<i32, i32> = HashMap::new();
            for n in data.iter_mut() {
                if !counts.contains_key(&n) {
                    counts.insert(*n, 1);
                } else {
                    *counts.get_mut(n).unwrap() += 1; // Normalement le unwrap ne devrait pas poser pb
                }
            }

            let mut sorted: Vec<_> = counts.iter().collect();
            sorted.sort_by_key(|(_, value)| Reverse(*value));

            println!("Result : {}", sorted[0].0 * sorted[1].0 * sorted[2].0);
        }
        Err(error) => println!("Error while reading file : {error}"),
    }
}
