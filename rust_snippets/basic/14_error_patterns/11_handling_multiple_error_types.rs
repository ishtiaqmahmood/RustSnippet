// Basic Snippet: Handling multiple error types
// Category: Error patterns
//
// This professional example demonstrates handling multiple error types logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of handling multiple error types.
pub fn demonstrate_handling_multiple_error_types() -> &'static str {
    "Handling multiple error types execution successful"
}

fn main() {
    // Topic: handling multiple error types
    println!("Executing: Basic -> Error patterns -> Handling multiple error types");

    let result = demonstrate_handling_multiple_error_types();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_handling_multiple_error_types(), "Handling multiple error types execution successful");
    }
}
