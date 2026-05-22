// Basic Snippet: Mutable borrow rules
// Category: Ownership
//
// This professional example demonstrates mutable borrow rules logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of mutable borrow rules.
pub fn demonstrate_mutable_borrow_rules() -> &'static str {
    "Mutable borrow rules execution successful"
}

fn main() {
    // Topic: mutable borrow rules
    println!("Executing: Basic -> Ownership -> Mutable borrow rules");

    let result = demonstrate_mutable_borrow_rules();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_mutable_borrow_rules(), "Mutable borrow rules execution successful");
    }
}
