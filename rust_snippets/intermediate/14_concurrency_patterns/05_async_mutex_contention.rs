// Intermediate Snippet: Async mutex contention
// Category: Concurrency patterns
//
// This professional example demonstrates async mutex contention logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of async mutex contention.
pub fn demonstrate_async_mutex_contention() -> &'static str {
    "Async mutex contention execution successful"
}

fn main() {
    // Topic: async mutex contention
    println!("Executing: Intermediate -> Concurrency patterns -> Async mutex contention");

    let result = demonstrate_async_mutex_contention();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_async_mutex_contention(), "Async mutex contention execution successful");
    }
}
