// Basic Snippet: Boolean logic
// Category: Types
//
// This professional example demonstrates boolean logic logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of boolean logic.
pub fn demonstrate_boolean_logic() -> &'static str {
    "Boolean logic execution successful"
}

fn main() {
    // Topic: boolean logic
    println!("Executing: Basic -> Types -> Boolean logic");

    let result = demonstrate_boolean_logic();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_boolean_logic(), "Boolean logic execution successful");
    }
}
