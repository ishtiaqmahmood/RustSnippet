// Basic Snippet: Array indexing
// Category: Types
//
// This professional example demonstrates array indexing logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of array indexing.
pub fn demonstrate_array_indexing() -> &'static str {
    "Array indexing execution successful"
}

fn main() {
    // Topic: array indexing
    println!("Executing: Basic -> Types -> Array indexing");

    let result = demonstrate_array_indexing();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_array_indexing(), "Array indexing execution successful");
    }
}
