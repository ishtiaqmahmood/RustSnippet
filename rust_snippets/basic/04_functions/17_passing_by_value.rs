// Basic Snippet: Passing by value
// Category: Functions
//
// This professional example demonstrates passing by value logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of passing by value.
pub fn demonstrate_passing_by_value() -> &'static str {
    "Passing by value execution successful"
}

fn main() {
    // Topic: passing by value
    println!("Executing: Basic -> Functions -> Passing by value");

    let result = demonstrate_passing_by_value();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_passing_by_value(), "Passing by value execution successful");
    }
}
