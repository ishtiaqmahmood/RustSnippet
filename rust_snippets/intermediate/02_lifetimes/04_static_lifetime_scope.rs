// Intermediate Snippet: Static lifetime scope
// Category: Lifetimes
//
// This professional example demonstrates static lifetime scope logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of static lifetime scope.
pub fn demonstrate_static_lifetime_scope() -> &'static str {
    "Static lifetime scope execution successful"
}

fn main() {
    // Topic: static lifetime scope
    println!("Executing: Intermediate -> Lifetimes -> Static lifetime scope");

    let result = demonstrate_static_lifetime_scope();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_static_lifetime_scope(), "Static lifetime scope execution successful");
    }
}
