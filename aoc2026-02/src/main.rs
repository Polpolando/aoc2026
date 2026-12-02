use std::{collections::HashMap, fs::File, io::Read};

fn main() {
    let mut program = read_input("input/input.txt");
    let len = program.len();
    program.truncate(len - 1);
    let waypoints = "roygbv".to_string();
    
    travel(waypoints.clone(), "roygbv".to_string());
    travel(waypoints.clone(), "vbgyor".to_string());
    travel(waypoints.clone(), "vvvvvv".to_string());
    travel(waypoints.clone(), program.clone());
    println!("==== Part 2 ====");
    rearrange("vrvbvg");
    travel(waypoints.clone(), rearrange("groovyyoyo"));
    travel(waypoints.clone(), rearrange("roygbvroygbvroygbv"));
    travel(waypoints.clone(), rearrange(&program.to_string()));
}

fn read_input(path: &str) -> String {
    let mut file = File::open(path).expect(&format!("Nie udało się otworzyć {}", path));
    let mut str = String::new();
    file.read_to_string(&mut str).expect(&format!("Nie udało się odczytać zawartości {}", path));
    str
}

fn travel(waypoints: String, program: String) {
    let mut waypoint_i = 1;
    let mut distance = 0;
    for next in program.chars() {
        loop {
            if let Some(location) = waypoints.chars().nth(waypoint_i) {
                if next == location { 
                    distance += 1;
                    waypoint_i += 1;
                    break; 
                }
                else { 
                    distance += 1;
                    waypoint_i += 1;
                }
            }
            else {
                waypoint_i = 0;
            }
        }
    }
    println!("{} - {}", program, distance);
}

fn rearrange(program: &str) -> String {
    let mut result = String::new();
    let mut char_count: HashMap<char, i32> = HashMap::new();
    let ideal_order = "rvbgyo";
    // Count chars
    for char in program.chars() {
        *char_count.entry(char).or_insert(0) += 1;
    }
    for char in ideal_order.chars() {
        let count: &i32 = char_count.get(&char).unwrap_or(&0);
        for _ in 0..*count {
            result.push(char); 
        }
    }
    println!("{result}");
    result
}
