// Basic Snippet: Simple function def
// Category: Functions
//
// This professional example demonstrates simple function def logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of simple function def.
pub fn demonstrate_simple_function_def() -> &'static str {
    "Simple function def execution successful"
}

fn main() {
    // Topic: simple function def
    println!("Executing: Basic -> Functions -> Simple function def");

    let result = demonstrate_simple_function_def();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_simple_function_def(), "Simple function def execution successful");
    }
}
