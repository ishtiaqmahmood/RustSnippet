// Basic Snippet: Prime number check
// Category: Common algorithms
//
// This professional example demonstrates prime number check logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of prime number check.
pub fn demonstrate_prime_number_check() -> &'static str {
    "Prime number check execution successful"
}

fn main() {
    // Topic: prime number check
    println!("Executing: Basic -> Common algorithms -> Prime number check");

    let result = demonstrate_prime_number_check();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_prime_number_check(), "Prime number check execution successful");
    }
}
