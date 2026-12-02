pub fn read_input(path: &str) -> String {
    std::fs::read_to_string(path).expect("Failed to read input")
}
pub fn read_lines(path: &str) -> Vec<String> {
    read_input(path).lines().map(String::from).collect()
}
