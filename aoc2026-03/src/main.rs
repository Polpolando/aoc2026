use helper::{Grid, Line, grid::GridView, read_input, read_lines};
fn main() {
    // part 1
    let input = read_lines("src/my_input.txt");
    let grid = Grid::from_lines(input.clone());
    println!("{}", count_squares(grid));
    println!("Part 2!!!");
    // part 2
    let grid = Grid::from_lines(input);
    let points = get_points(&grid, '#');
    println!("{}", count_diag_squares(&points));
}
// part 2
// for every point '#' in the grid i will check every other point and store the vector that points
// towards it
// then i will rotate that vector 90 degrees clockwise and check if there exists a point at the end
// of that vector starting at point1 and point2
//
// Dobra nie wiem po co po angielsku pisalem tak z automatu ale te rozwiązanie jest okropne. Trzeba
// było czekać z 10 sekund na rezultat. Do dupy!!!

/// Creates a list of points in a grid
fn get_points(grid: &Grid<char>, char: char) -> Vec<(usize, usize)> {
    let mut points = Vec::new();
    for y in 0..grid.size_y {
        for x in 0..grid.size_x {
            if grid.get(x, y) == Some(&char) { points.push((x, y)) };
        }
    }
    points
}

fn count_diag_squares(points: &Vec<(usize, usize)>) -> u32 {
    let mut squares = 0;
    let mut sides: Vec<Line> = Vec::new();
    for origin in points {
        for point in points {
            // Don't check if you can make square with yourself
            if origin == point { continue; }

            let to_i32 = 
                |(x, y): (usize, usize)| (x as i32, y as i32);

            let (o_x, o_y) = to_i32(origin.clone());
            let (p_x, p_y) = to_i32(point.clone());

            let vector = (p_x - o_x, p_y - o_y);
            let rotated = (-vector.1, vector.0); // 90° clockwise
            
            // get third and fourth corner
            let (third_x, third_y) = (o_x + rotated.0, o_y + rotated.1);
            let (fourth_x, fourth_y) = (p_x + rotated.0, p_y + rotated.1);

            // check if below zero, if so check another point
            if third_x < 0 || third_y < 0 || fourth_x < 0 || fourth_y < 0 { continue; }

            let third: (usize, usize) = (third_x.try_into().ok().unwrap(), third_y.try_into().ok().unwrap());
            let fourth: (usize, usize) = (fourth_x.try_into().ok().unwrap(), fourth_y.try_into().ok().unwrap());
            // Check if third and fourth square points exist in grid
            if points.contains(&third) && points.contains(&fourth) {
                // But before we add a square we need to check if it's lines weren't already
                // accounted for, if so we already found this square
                let found_square: Vec<Line> = vec![
                    Line { a: origin.clone(), b: point.clone() },
                    Line { a: origin.clone(), b: third.clone() },
                    Line { a: point.clone(), b: fourth.clone() },
                    Line { a: third.clone() , b: fourth.clone() },
                ];
                if found_square.iter().all(|line| sides.contains(line)) {
                    continue;
                }
                // Finally found a square!
                squares += 1;
                sides.extend(found_square);
            }
        }
    }
    squares
}

// part 1
fn count_squares(grid: Grid<char>) -> u32 {
    let mut squares = 0;
    let square_size: usize = 2;
    let square_max_size = grid.size_x;

    for size in square_size..=square_max_size {
        for y in 0..square_max_size {
            for x in 0..square_max_size {
                let slice = match grid.slice(x..x+size, y..y+size) {
                    Some(s) => s,
                    None => break,
                };
                if assert_corners(slice, &'#') {
                    squares += 1;
                }
            }
        }
    }
    squares
}
fn assert_corners(slice: GridView<char>, character: &char) -> bool {
    let size_x = slice.size_x;
    let size_y = slice.size_y;
    slice.get(0, 0).is_some_and(|c| c == character) &&
    slice.get(size_x-1, 0).is_some_and(|c| c == character) &&
    slice.get(size_x-1, size_y-1).is_some_and(|c| c == character) &&
    slice.get(0, size_y-1).is_some_and(|c| c == character)
}
