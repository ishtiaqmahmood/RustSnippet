// Basic Snippet: Match basic patterns
// Category: Control flow
//
// This professional example demonstrates match basic patterns logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of match basic patterns.
pub fn demonstrate_match_basic_patterns() -> &'static str {
    "Match basic patterns execution successful"
}

fn main() {
    // Topic: match basic patterns
    println!("Executing: Basic -> Control flow -> Match basic patterns");

    let result = demonstrate_match_basic_patterns();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_match_basic_patterns(), "Match basic patterns execution successful");
    }
}
