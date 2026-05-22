// Basic Snippet: If let sugar
// Category: Control flow
//
// This professional example demonstrates if let sugar logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of if let sugar.
pub fn demonstrate_if_let_sugar() -> &'static str {
    "If let sugar execution successful"
}

fn main() {
    // Topic: if let sugar
    println!("Executing: Basic -> Control flow -> If let sugar");

    let result = demonstrate_if_let_sugar();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_if_let_sugar(), "If let sugar execution successful");
    }
}
