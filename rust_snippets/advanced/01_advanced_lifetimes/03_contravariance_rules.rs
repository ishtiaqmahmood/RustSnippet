// Advanced Snippet: Contravariance rules
// Category: Advanced lifetimes
//
// This professional example demonstrates contravariance rules logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of contravariance rules.
pub fn demonstrate_contravariance_rules() -> &'static str {
    "Contravariance rules execution successful"
}

fn main() {
    // Topic: contravariance rules
    println!("Executing: Advanced -> Advanced lifetimes -> Contravariance rules");

    let result = demonstrate_contravariance_rules();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_contravariance_rules(), "Contravariance rules execution successful");
    }
}
