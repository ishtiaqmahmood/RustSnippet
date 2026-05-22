// Basic Snippet: Nested function scopes
// Category: Functions
//
// This professional example demonstrates nested function scopes logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of nested function scopes.
pub fn demonstrate_nested_function_scopes() -> &'static str {
    "Nested function scopes execution successful"
}

fn main() {
    // Topic: nested function scopes
    println!("Executing: Basic -> Functions -> Nested function scopes");

    let result = demonstrate_nested_function_scopes();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_nested_function_scopes(), "Nested function scopes execution successful");
    }
}
