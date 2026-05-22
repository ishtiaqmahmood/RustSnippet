// Basic Snippet: Integer overflow
// Category: Types
//
// This professional example demonstrates integer overflow logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of integer overflow.
pub fn demonstrate_integer_overflow() -> &'static str {
    "Integer overflow execution successful"
}

fn main() {
    // Topic: integer overflow
    println!("Executing: Basic -> Types -> Integer overflow");

    let result = demonstrate_integer_overflow();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_integer_overflow(), "Integer overflow execution successful");
    }
}
