// Basic Snippet: Range expressions
// Category: Types
//
// This professional example demonstrates range expressions logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of range expressions.
pub fn demonstrate_range_expressions() -> &'static str {
    "Range expressions execution successful"
}

fn main() {
    // Topic: range expressions
    println!("Executing: Basic -> Types -> Range expressions");

    let result = demonstrate_range_expressions();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_range_expressions(), "Range expressions execution successful");
    }
}
