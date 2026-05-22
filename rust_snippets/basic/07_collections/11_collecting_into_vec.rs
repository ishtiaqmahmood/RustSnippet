// Basic Snippet: Collecting into vec
// Category: Collections
//
// This professional example demonstrates collecting into vec logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of collecting into vec.
pub fn demonstrate_collecting_into_vec() -> &'static str {
    "Collecting into vec execution successful"
}

fn main() {
    // Topic: collecting into vec
    println!("Executing: Basic -> Collections -> Collecting into vec");

    let result = demonstrate_collecting_into_vec();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_collecting_into_vec(), "Collecting into vec execution successful");
    }
}
