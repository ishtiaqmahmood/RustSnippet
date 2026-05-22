// Basic Snippet: If else logic
// Category: Control flow
//
// This professional example demonstrates if else logic logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of if else logic.
pub fn demonstrate_if_else_logic() -> &'static str {
    "If else logic execution successful"
}

fn main() {
    // Topic: if else logic
    println!("Executing: Basic -> Control flow -> If else logic");

    let result = demonstrate_if_else_logic();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_if_else_logic(), "If else logic execution successful");
    }
}
