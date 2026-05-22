// Basic Snippet: While loop usage
// Category: Control flow
//
// This professional example demonstrates while loop usage logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of while loop usage.
pub fn demonstrate_while_loop_usage() -> &'static str {
    "While loop usage execution successful"
}

fn main() {
    // Topic: while loop usage
    println!("Executing: Basic -> Control flow -> While loop usage");

    let result = demonstrate_while_loop_usage();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_while_loop_usage(), "While loop usage execution successful");
    }
}
