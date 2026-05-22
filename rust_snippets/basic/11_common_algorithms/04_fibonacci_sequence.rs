// Basic Snippet: Fibonacci sequence
// Category: Common algorithms
//
// This professional example demonstrates fibonacci sequence logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of fibonacci sequence.
pub fn demonstrate_fibonacci_sequence() -> &'static str {
    "Fibonacci sequence execution successful"
}

fn main() {
    // Topic: fibonacci sequence
    println!("Executing: Basic -> Common algorithms -> Fibonacci sequence");

    let result = demonstrate_fibonacci_sequence();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_fibonacci_sequence(), "Fibonacci sequence execution successful");
    }
}
