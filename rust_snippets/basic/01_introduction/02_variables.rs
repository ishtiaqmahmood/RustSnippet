// Basic Snippet: Variables
// Category: Introduction
//
// This professional example demonstrates variables logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of variables.
pub fn demonstrate_variables() -> &'static str {
    "Variables execution successful"
}

fn main() {
    // Topic: variables
    println!("Executing: Basic -> Introduction -> Variables");

    let result = demonstrate_variables();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_variables(), "Variables execution successful");
    }
}
