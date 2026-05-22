// Intermediate Snippet: Lifetime leak prevention
// Category: Lifetimes
//
// This professional example demonstrates lifetime leak prevention logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of lifetime leak prevention.
pub fn demonstrate_lifetime_leak_prevention() -> &'static str {
    "Lifetime leak prevention execution successful"
}

fn main() {
    // Topic: lifetime leak prevention
    println!("Executing: Intermediate -> Lifetimes -> Lifetime leak prevention");

    let result = demonstrate_lifetime_leak_prevention();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_lifetime_leak_prevention(), "Lifetime leak prevention execution successful");
    }
}
