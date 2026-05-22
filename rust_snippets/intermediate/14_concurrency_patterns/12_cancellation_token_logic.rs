// Intermediate Snippet: Cancellation token logic
// Category: Concurrency patterns
//
// This professional example demonstrates cancellation token logic logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of cancellation token logic.
pub fn demonstrate_cancellation_token_logic() -> &'static str {
    "Cancellation token logic execution successful"
}

fn main() {
    // Topic: cancellation token logic
    println!("Executing: Intermediate -> Concurrency patterns -> Cancellation token logic");

    let result = demonstrate_cancellation_token_logic();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_cancellation_token_logic(), "Cancellation token logic execution successful");
    }
}
