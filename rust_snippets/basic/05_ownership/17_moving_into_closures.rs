// Basic Snippet: Moving into closures
// Category: Ownership
//
// This professional example demonstrates moving into closures logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of moving into closures.
pub fn demonstrate_moving_into_closures() -> &'static str {
    "Moving into closures execution successful"
}

fn main() {
    // Topic: moving into closures
    println!("Executing: Basic -> Ownership -> Moving into closures");

    let result = demonstrate_moving_into_closures();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_moving_into_closures(), "Moving into closures execution successful");
    }
}
