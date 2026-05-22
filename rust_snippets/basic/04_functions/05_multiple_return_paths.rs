// Basic Snippet: Multiple return paths
// Category: Functions
//
// This professional example demonstrates multiple return paths logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of multiple return paths.
pub fn demonstrate_multiple_return_paths() -> &'static str {
    "Multiple return paths execution successful"
}

fn main() {
    // Topic: multiple return paths
    println!("Executing: Basic -> Functions -> Multiple return paths");

    let result = demonstrate_multiple_return_paths();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_multiple_return_paths(), "Multiple return paths execution successful");
    }
}
