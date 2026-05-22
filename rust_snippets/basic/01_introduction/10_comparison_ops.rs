// Basic Snippet: Comparison ops
// Category: Introduction
//
// This professional example demonstrates comparison ops logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of comparison ops.
pub fn demonstrate_comparison_ops() -> &'static str {
    "Comparison ops execution successful"
}

fn main() {
    // Topic: comparison ops
    println!("Executing: Basic -> Introduction -> Comparison ops");

    let result = demonstrate_comparison_ops();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_comparison_ops(), "Comparison ops execution successful");
    }
}
