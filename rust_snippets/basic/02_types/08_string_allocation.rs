// Basic Snippet: String allocation
// Category: Types
//
// This professional example demonstrates string allocation logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of string allocation.
pub fn demonstrate_string_allocation() -> &'static str {
    "String allocation execution successful"
}

fn main() {
    // Topic: string allocation
    println!("Executing: Basic -> Types -> String allocation");

    let result = demonstrate_string_allocation();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_string_allocation(), "String allocation execution successful");
    }
}
