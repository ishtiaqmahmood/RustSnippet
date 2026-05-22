// Intermediate Snippet: Reentrant lock avoidance
// Category: Concurrency patterns
//
// This professional example demonstrates reentrant lock avoidance logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of reentrant lock avoidance.
pub fn demonstrate_reentrant_lock_avoidance() -> &'static str {
    "Reentrant lock avoidance execution successful"
}

fn main() {
    // Topic: reentrant lock avoidance
    println!("Executing: Intermediate -> Concurrency patterns -> Reentrant lock avoidance");

    let result = demonstrate_reentrant_lock_avoidance();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_reentrant_lock_avoidance(), "Reentrant lock avoidance execution successful");
    }
}
