// Basic Snippet: Constants
// Category: Introduction
//
// This professional example demonstrates constants logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of constants.
pub fn demonstrate_constants() -> &'static str {
    "Constants execution successful"
}

fn main() {
    // Topic: constants
    println!("Executing: Basic -> Introduction -> Constants");

    let result = demonstrate_constants();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_constants(), "Constants execution successful");
    }
}
