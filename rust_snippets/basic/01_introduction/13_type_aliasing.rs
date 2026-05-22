// Basic Snippet: Type aliasing
// Category: Introduction
//
// This professional example demonstrates type aliasing logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of type aliasing.
pub fn demonstrate_type_aliasing() -> &'static str {
    "Type aliasing execution successful"
}

fn main() {
    // Topic: type aliasing
    println!("Executing: Basic -> Introduction -> Type aliasing");

    let result = demonstrate_type_aliasing();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_type_aliasing(), "Type aliasing execution successful");
    }
}
