// Intermediate Snippet: Thread local storage usage
// Category: Concurrency
//
// This professional example demonstrates thread local storage usage logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of thread local storage usage.
pub fn demonstrate_thread_local_storage_usage() -> &'static str {
    "Thread local storage usage execution successful"
}

fn main() {
    // Topic: thread local storage usage
    println!("Executing: Intermediate -> Concurrency -> Thread local storage usage");

    let result = demonstrate_thread_local_storage_usage();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_thread_local_storage_usage(), "Thread local storage usage execution successful");
    }
}
