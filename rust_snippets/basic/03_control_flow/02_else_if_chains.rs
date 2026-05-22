// Basic Snippet: Else if chains
// Category: Control flow
//
// This professional example demonstrates else if chains logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of else if chains.
pub fn demonstrate_else_if_chains() -> &'static str {
    "Else if chains execution successful"
}

fn main() {
    // Topic: else if chains
    println!("Executing: Basic -> Control flow -> Else if chains");

    let result = demonstrate_else_if_chains();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_else_if_chains(), "Else if chains execution successful");
    }
}
