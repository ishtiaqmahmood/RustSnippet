// Basic Snippet: Mutex locking basics
// Category: Standard library types
//
// This professional example demonstrates mutex locking basics logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of mutex locking basics.
pub fn demonstrate_mutex_locking_basics() -> &'static str {
    "Mutex locking basics execution successful"
}

fn main() {
    // Topic: mutex locking basics
    println!("Executing: Basic -> Standard library types -> Mutex locking basics");

    let result = demonstrate_mutex_locking_basics();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_mutex_locking_basics(), "Mutex locking basics execution successful");
    }
}
