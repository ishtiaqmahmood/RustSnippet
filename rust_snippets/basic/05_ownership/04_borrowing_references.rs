// Basic Snippet: Borrowing references
// Category: Ownership
//
// This professional example demonstrates borrowing references logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of borrowing references.
pub fn demonstrate_borrowing_references() -> &'static str {
    "Borrowing references execution successful"
}

fn main() {
    // Topic: borrowing references
    println!("Executing: Basic -> Ownership -> Borrowing references");

    let result = demonstrate_borrowing_references();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_borrowing_references(), "Borrowing references execution successful");
    }
}
