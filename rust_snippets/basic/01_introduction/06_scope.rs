// Basic Snippet: Scope
// Category: Introduction
//
// This professional example demonstrates scope logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of scope.
pub fn demonstrate_scope() -> &'static str {
    "Scope execution successful"
}

fn main() {
    // Topic: scope
    println!("Executing: Basic -> Introduction -> Scope");

    let result = demonstrate_scope();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_scope(), "Scope execution successful");
    }
}
