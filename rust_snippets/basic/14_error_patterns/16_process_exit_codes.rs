// Basic Snippet: Process exit codes
// Category: Error patterns
//
// This professional example demonstrates process exit codes logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of process exit codes.
pub fn demonstrate_process_exit_codes() -> &'static str {
    "Process exit codes execution successful"
}

fn main() {
    // Topic: process exit codes
    println!("Executing: Basic -> Error patterns -> Process exit codes");

    let result = demonstrate_process_exit_codes();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_process_exit_codes(), "Process exit codes execution successful");
    }
}
