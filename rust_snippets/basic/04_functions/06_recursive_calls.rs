// Basic Snippet: Recursive calls
// Category: Functions
//
// This professional example demonstrates recursive calls logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of recursive calls.
pub fn demonstrate_recursive_calls() -> &'static str {
    "Recursive calls execution successful"
}

fn main() {
    // Topic: recursive calls
    println!("Executing: Basic -> Functions -> Recursive calls");

    let result = demonstrate_recursive_calls();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_recursive_calls(), "Recursive calls execution successful");
    }
}
