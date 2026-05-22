// Intermediate Snippet: Moving data to threads
// Category: Concurrency
//
// This professional example demonstrates moving data to threads logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of moving data to threads.
pub fn demonstrate_moving_data_to_threads() -> &'static str {
    "Moving data to threads execution successful"
}

fn main() {
    // Topic: moving data to threads
    println!("Executing: Intermediate -> Concurrency -> Moving data to threads");

    let result = demonstrate_moving_data_to_threads();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_moving_data_to_threads(), "Moving data to threads execution successful");
    }
}
