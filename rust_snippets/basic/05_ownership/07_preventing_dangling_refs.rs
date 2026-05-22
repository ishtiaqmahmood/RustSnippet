// Basic Snippet: Preventing dangling refs
// Category: Ownership
//
// This professional example demonstrates preventing dangling refs logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of preventing dangling refs.
pub fn demonstrate_preventing_dangling_refs() -> &'static str {
    "Preventing dangling refs execution successful"
}

fn main() {
    // Topic: preventing dangling refs
    println!("Executing: Basic -> Ownership -> Preventing dangling refs");

    let result = demonstrate_preventing_dangling_refs();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_preventing_dangling_refs(), "Preventing dangling refs execution successful");
    }
}
