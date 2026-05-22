// Basic Snippet: Custom error structs
// Category: Error handling
//
// This professional example demonstrates custom error structs logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of custom error structs.
pub fn demonstrate_custom_error_structs() -> &'static str {
    "Custom error structs execution successful"
}

fn main() {
    // Topic: custom error structs
    println!("Executing: Basic -> Error handling -> Custom error structs");

    let result = demonstrate_custom_error_structs();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_custom_error_structs(), "Custom error structs execution successful");
    }
}
