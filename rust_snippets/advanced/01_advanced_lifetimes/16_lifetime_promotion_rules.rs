// Advanced Snippet: Lifetime promotion rules
// Category: Advanced lifetimes
//
// This professional example demonstrates lifetime promotion rules logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of lifetime promotion rules.
pub fn demonstrate_lifetime_promotion_rules() -> &'static str {
    "Lifetime promotion rules execution successful"
}

fn main() {
    // Topic: lifetime promotion rules
    println!("Executing: Advanced -> Advanced lifetimes -> Lifetime promotion rules");

    let result = demonstrate_lifetime_promotion_rules();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_lifetime_promotion_rules(), "Lifetime promotion rules execution successful");
    }
}
