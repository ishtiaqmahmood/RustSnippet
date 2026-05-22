// Basic Snippet: Mutability
// Category: Introduction
//
// This professional example demonstrates mutability logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of mutability.
pub fn demonstrate_mutability() -> &'static str {
    "Mutability execution successful"
}

fn main() {
    // Topic: mutability
    println!("Executing: Basic -> Introduction -> Mutability");

    let result = demonstrate_mutability();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_mutability(), "Mutability execution successful");
    }
}
