pub fn status_line(agent: &str, task: &str, percent: u32) -> String {
    // Your code here
    let agent = agent.trim().to_uppercase();
    let task = task.trim();
    let percent = if percent > 100 { 100 } else { percent };
    return format!("[{agent}] {task}: {percent}%")
}

// Example usage
pub fn main() {
    let line = status_line("claus-1", "Sorting letters", 42);
    assert_eq!(line, "[CLAUS-1] Sorting letters: 42%");

    let line = status_line("  claus-1 ", " Wrapping gifts ", 250);
    assert_eq!(line, "[CLAUS-1] Wrapping gifts: 100%");
}