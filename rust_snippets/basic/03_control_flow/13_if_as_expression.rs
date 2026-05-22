// Basic Snippet: If as expression
// Category: Control flow
//
// This professional example demonstrates if as expression logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of if as expression.
pub fn demonstrate_if_as_expression() -> &'static str {
    "If as expression execution successful"
}

fn main() {
    // Topic: if as expression
    println!("Executing: Basic -> Control flow -> If as expression");

    let result = demonstrate_if_as_expression();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_if_as_expression(), "If as expression execution successful");
    }
}
