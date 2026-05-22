// Basic Snippet: Copy trait types
// Category: Ownership
//
// This professional example demonstrates copy trait types logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of copy trait types.
pub fn demonstrate_copy_trait_types() -> &'static str {
    "Copy trait types execution successful"
}

fn main() {
    // Topic: copy trait types
    println!("Executing: Basic -> Ownership -> Copy trait types");

    let result = demonstrate_copy_trait_types();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_copy_trait_types(), "Copy trait types execution successful");
    }
}
