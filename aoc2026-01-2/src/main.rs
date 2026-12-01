use std::{
    collections::HashMap,
    fs,
    io::{self, BufRead, BufReader},
};

fn main() {
    let input_file = fs::File::open("src/input.txt").expect("Nie umiem otworzyc input.txt");
    let reader = BufReader::new(input_file);
    let mut id_count: HashMap<u32, u32> = HashMap::new();

    // Counts all IDs
    for line in reader.lines() {
        let id: u32 = line.unwrap().parse().unwrap();
        match id_count.get(&id) {
            Some(count) => {
                id_count.insert(id, count + 1);
            }
            None => {
                id_count.insert(id, 1);
            }
        }
    }
    dbg!(&id_count);
    let result = get_3_smallest(id_count);
    println!("{}, {}, {}", result.0, result.1, result.2);
    println!("{}", result.0 * result.1 * result.2);
}

fn get_3_smallest(mut map: HashMap<u32, u32>) -> (u32, u32, u32) {
    // find first max
    let first = find_min(&map);
    // find second max
    map.remove(&first.0);
    let second = find_min(&map);
    // find third max
    map.remove(&second.0);
    let third = find_min(&map);

    (first.0, second.0, third.0)
}

fn find_min(map: &HashMap<u32, u32>) -> (u32, u32) {
    let mut result: (u32, u32) = (0, u32::MAX);
    for (key, val) in map {
        if val < &result.1 {
            result = (*key, *val);
        }
    }
    result
}
