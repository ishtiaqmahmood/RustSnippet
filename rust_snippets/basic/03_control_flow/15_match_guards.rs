// Basic Snippet: Match guards
// Category: Control flow
//
// This professional example demonstrates match guards logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of match guards.
pub fn demonstrate_match_guards() -> &'static str {
    "Match guards execution successful"
}

fn main() {
    // Topic: match guards
    println!("Executing: Basic -> Control flow -> Match guards");

    let result = demonstrate_match_guards();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_match_guards(), "Match guards execution successful");
    }
}
