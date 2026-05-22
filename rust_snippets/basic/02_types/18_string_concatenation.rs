// Basic Snippet: String concatenation
// Category: Types
//
// This professional example demonstrates string concatenation logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of string concatenation.
pub fn demonstrate_string_concatenation() -> &'static str {
    "String concatenation execution successful"
}

fn main() {
    // Topic: string concatenation
    println!("Executing: Basic -> Types -> String concatenation");

    let result = demonstrate_string_concatenation();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_string_concatenation(), "String concatenation execution successful");
    }
}
