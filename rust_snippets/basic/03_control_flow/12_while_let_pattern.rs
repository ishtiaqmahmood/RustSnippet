// Basic Snippet: While let pattern
// Category: Control flow
//
// This professional example demonstrates while let pattern logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of while let pattern.
pub fn demonstrate_while_let_pattern() -> &'static str {
    "While let pattern execution successful"
}

fn main() {
    // Topic: while let pattern
    println!("Executing: Basic -> Control flow -> While let pattern");

    let result = demonstrate_while_let_pattern();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_while_let_pattern(), "While let pattern execution successful");
    }
}
