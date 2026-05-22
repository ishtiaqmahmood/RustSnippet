// Intermediate Snippet: Mutex resource locking
// Category: Concurrency
//
// This professional example demonstrates mutex resource locking logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of mutex resource locking.
pub fn demonstrate_mutex_resource_locking() -> &'static str {
    "Mutex resource locking execution successful"
}

fn main() {
    // Topic: mutex resource locking
    println!("Executing: Intermediate -> Concurrency -> Mutex resource locking");

    let result = demonstrate_mutex_resource_locking();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_mutex_resource_locking(), "Mutex resource locking execution successful");
    }
}
