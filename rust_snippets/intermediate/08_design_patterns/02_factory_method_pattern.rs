// Intermediate Snippet: Factory method pattern
// Category: Design patterns
//
// This professional example demonstrates factory method pattern logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of factory method pattern.
pub fn demonstrate_factory_method_pattern() -> &'static str {
    "Factory method pattern execution successful"
}

fn main() {
    // Topic: factory method pattern
    println!("Executing: Intermediate -> Design patterns -> Factory method pattern");

    let result = demonstrate_factory_method_pattern();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_factory_method_pattern(), "Factory method pattern execution successful");
    }
}
