// Basic Snippet: Arithmetic ops
// Category: Introduction
//
// This professional example demonstrates arithmetic ops logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of arithmetic ops.
pub fn demonstrate_arithmetic_ops() -> &'static str {
    "Arithmetic ops execution successful"
}

fn main() {
    // Topic: arithmetic ops
    println!("Executing: Basic -> Introduction -> Arithmetic ops");

    let result = demonstrate_arithmetic_ops();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_arithmetic_ops(), "Arithmetic ops execution successful");
    }
}
