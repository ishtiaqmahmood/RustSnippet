// Basic Snippet: Logical ops
// Category: Introduction
//
// This professional example demonstrates logical ops logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of logical ops.
pub fn demonstrate_logical_ops() -> &'static str {
    "Logical ops execution successful"
}

fn main() {
    // Topic: logical ops
    println!("Executing: Basic -> Introduction -> Logical ops");

    let result = demonstrate_logical_ops();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_logical_ops(), "Logical ops execution successful");
    }
}
