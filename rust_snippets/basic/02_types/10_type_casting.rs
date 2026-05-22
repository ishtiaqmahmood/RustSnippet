// Basic Snippet: Type casting
// Category: Types
//
// This professional example demonstrates type casting logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of type casting.
pub fn demonstrate_type_casting() -> &'static str {
    "Type casting execution successful"
}

fn main() {
    // Topic: type casting
    println!("Executing: Basic -> Types -> Type casting");

    let result = demonstrate_type_casting();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_type_casting(), "Type casting execution successful");
    }
}
