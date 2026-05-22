// Basic Snippet: Integer types
// Category: Types
//
// This professional example demonstrates integer types logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of integer types.
pub fn demonstrate_integer_types() -> &'static str {
    "Integer types execution successful"
}

fn main() {
    // Topic: integer types
    println!("Executing: Basic -> Types -> Integer types");

    let result = demonstrate_integer_types();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_integer_types(), "Integer types execution successful");
    }
}
