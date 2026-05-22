// Basic Snippet: Returning references
// Category: Ownership
//
// This professional example demonstrates returning references logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of returning references.
pub fn demonstrate_returning_references() -> &'static str {
    "Returning references execution successful"
}

fn main() {
    // Topic: returning references
    println!("Executing: Basic -> Ownership -> Returning references");

    let result = demonstrate_returning_references();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_returning_references(), "Returning references execution successful");
    }
}
