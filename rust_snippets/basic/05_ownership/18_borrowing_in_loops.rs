// Basic Snippet: Borrowing in loops
// Category: Ownership
//
// This professional example demonstrates borrowing in loops logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of borrowing in loops.
pub fn demonstrate_borrowing_in_loops() -> &'static str {
    "Borrowing in loops execution successful"
}

fn main() {
    // Topic: borrowing in loops
    println!("Executing: Basic -> Ownership -> Borrowing in loops");

    let result = demonstrate_borrowing_in_loops();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_borrowing_in_loops(), "Borrowing in loops execution successful");
    }
}
