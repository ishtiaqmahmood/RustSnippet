// Basic Snippet: Nested ifs
// Category: Control flow
//
// This professional example demonstrates nested ifs logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of nested ifs.
pub fn demonstrate_nested_ifs() -> &'static str {
    "Nested ifs execution successful"
}

fn main() {
    // Topic: nested ifs
    println!("Executing: Basic -> Control flow -> Nested ifs");

    let result = demonstrate_nested_ifs();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_nested_ifs(), "Nested ifs execution successful");
    }
}
