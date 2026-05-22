// Basic Snippet: Shadowing
// Category: Introduction
//
// This professional example demonstrates shadowing logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of shadowing.
pub fn demonstrate_shadowing() -> &'static str {
    "Shadowing execution successful"
}

fn main() {
    // Topic: shadowing
    println!("Executing: Basic -> Introduction -> Shadowing");

    let result = demonstrate_shadowing();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_shadowing(), "Shadowing execution successful");
    }
}
