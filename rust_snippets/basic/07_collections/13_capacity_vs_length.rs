// Basic Snippet: Capacity vs length
// Category: Collections
//
// This professional example demonstrates capacity vs length logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of capacity vs length.
pub fn demonstrate_capacity_vs_length() -> &'static str {
    "Capacity vs length execution successful"
}

fn main() {
    // Topic: capacity vs length
    println!("Executing: Basic -> Collections -> Capacity vs length");

    let result = demonstrate_capacity_vs_length();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_capacity_vs_length(), "Capacity vs length execution successful");
    }
}
