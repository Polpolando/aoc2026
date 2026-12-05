use helper::{read_input, read_lines};

fn main() {
    // testing
    let test_barcodes = read_lines("src/test_in.txt");

    // part 1
    let real_barcodes = read_lines("src/input.txt");
    let real_total = total_instructions(&real_barcodes);
    println!("Sum: {real_total}");

    // Part 2
    let realer_barcode = read_input("src/input.txt").replace('\n', "");
    println!("{realer_barcode}");
    let realer_total = total_instructions(&vec!(realer_barcode));
    println!("Sum: {realer_total}");
}

/// Finds a program in a smarter way
//i give up
fn smart_program_finder(code: &str) -> String {
    let bytes = code.as_bytes();

    for len in 1..=bytes.len() {
        let mut pattern = vec![b'?'; len];
        let mut valid = true;

        for i in 0..bytes.len() {
            if bytes[i] == b'?' {
                continue;
            }

            let slot = &mut pattern[i % len];

            if *slot == b'?' {
                *slot = bytes[i];
            } else if *slot != bytes[i] {
                valid = false;
                break;
            }
        }

        if valid {
            return String::from_utf8(pattern).unwrap();
        }
    }

    String::new()
}

/// Analyzes barcode's every i-th char (i * 1, i * 2, ...)
/// and returns the first character that isn't '?'
/// otherwise returns 'r'
fn find_possible_char(barcode: &str, index: usize, step: usize) -> char {
    let barcode_chars: Vec<char> = barcode.chars().collect();
    for i in (index..barcode.len()).step_by(step + 1) {
        let char_i = barcode_chars.get(i).unwrap();
        if char_i != &'?' { return char_i.clone(); }
    }
    'r'
}

fn total_instructions(barcodes: &Vec<String>) -> u32 {
    let mut result = 0;
    for code in barcodes {
        result += smart_program_finder(code).len();
    }
    result as u32
}

//fn count_instructions(code: &str) -> u32 {
    //let mut result = 0;
    //let program: String;
    //let mut shortest_pattern: String = get_shortest_pattern(code);
    //if shortest_pattern.is_empty() { shortest_pattern = "r".to_string(); }
    //result = shortest_pattern.len();
    //println!("found {shortest_pattern} for {code}: {result} instructions");
    //result as u32
//}

/// Gets the shortest repeating sequence
/// Example:
/// rgbrgbrgbr -> rgb 
//fn get_shortest_pattern(code: &str) -> String{
    //let mut result = String::new();
    //let trimmed = code.trim_matches(|c| c == '?');

    //for pat_len in 1..=trimmed.len() {
        //let mut found = false;
        //let possibilities = get_possibilities(&trimmed[0..pat_len]);
        //for pattern in possibilities{
            //for p in get_shifted(&pattern) {
                //if test_pattern(code, &p) { found = true; result = p; break; };
            //}
        //}
        //if found { break; }
    //}

    //result
//}

fn get_possibilities(pattern: &str) -> Vec<String> {
    let chars = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut result = vec![String::new()];

    for c in pattern.chars() {
        if c == '?' {
            result = result
                .iter()
                .flat_map(|prefix| {
                    chars.iter().map(move |&replacement| {
                        format!("{prefix}{replacement}")
                    })
                })
            .collect();
            } else {
                for string in &mut result {
                    string.push(c);
                }
        }
    }

    result
}


fn get_shifted(pattern: &str) -> Vec<String> {
    let mut shifted: Vec<String> = Vec::new();

    for mid in 0..pattern.len() {
        let splits = pattern.split_at(mid);
        let mut swapped: String = splits.1.to_string();
        swapped.push_str(splits.0);
        shifted.push(swapped);
    }

    shifted
}

fn test_pattern(code: &str, pattern: &str) -> bool {
    let code = code.as_bytes();
    let pattern = pattern.as_bytes();

    if pattern.is_empty() {
        return false;
    }

    for i in pattern.len()..code.len() {
        let a = code[i];
        let b = pattern[i % pattern.len()];

        if a != b && a != b'?' && b != b'?' {
            return false;
        }
    }

    true
}
