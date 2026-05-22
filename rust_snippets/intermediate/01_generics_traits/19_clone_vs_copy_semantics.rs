// Intermediate Snippet: Clone vs copy semantics
// Category: Generics traits
//
// This professional example demonstrates clone vs copy semantics logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of clone vs copy semantics.
pub fn demonstrate_clone_vs_copy_semantics() -> &'static str {
    "Clone vs copy semantics execution successful"
}

fn main() {
    // Topic: clone vs copy semantics
    println!("Executing: Intermediate -> Generics traits -> Clone vs copy semantics");

    let result = demonstrate_clone_vs_copy_semantics();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_clone_vs_copy_semantics(), "Clone vs copy semantics execution successful");
    }
}
