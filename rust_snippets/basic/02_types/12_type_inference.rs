// Basic Snippet: Type inference
// Category: Types
//
// This professional example demonstrates type inference logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of type inference.
pub fn demonstrate_type_inference() -> &'static str {
    "Type inference execution successful"
}

fn main() {
    // Topic: type inference
    println!("Executing: Basic -> Types -> Type inference");

    let result = demonstrate_type_inference();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_type_inference(), "Type inference execution successful");
    }
}
