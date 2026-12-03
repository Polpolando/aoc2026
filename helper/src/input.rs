pub fn read_input(path: &str) -> String {
    std::fs::read_to_string(path).expect("Failed to read input").trim().to_string()
}
pub fn read_lines(path: &str) -> Vec<String> {
    read_input(path).lines().map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_input() {
        let path = "src/grid_test.txt"; 
        let output = read_input(path);
        dbg!(&output);
        assert_eq!(output, "#...#\n.....\n.....\n.....\n#...#");
    }
    #[test]
    fn check_lines() {
        let path = "src/grid_test.txt"; 
        let expected = vec![
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        ];
        let output = read_lines(path);
        dbg!(&output);
        assert_eq!(output, expected);
    }
}
