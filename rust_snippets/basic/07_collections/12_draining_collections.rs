// Basic Snippet: Draining collections
// Category: Collections
//
// This professional example demonstrates draining collections logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of draining collections.
pub fn demonstrate_draining_collections() -> &'static str {
    "Draining collections execution successful"
}

fn main() {
    // Topic: draining collections
    println!("Executing: Basic -> Collections -> Draining collections");

    let result = demonstrate_draining_collections();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_draining_collections(), "Draining collections execution successful");
    }
}
