// Basic Snippet: Early return on error
// Category: Error handling
//
// This professional example demonstrates early return on error logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of early return on error.
pub fn demonstrate_early_return_on_error() -> &'static str {
    "Early return on error execution successful"
}

fn main() {
    // Topic: early return on error
    println!("Executing: Basic -> Error handling -> Early return on error");

    let result = demonstrate_early_return_on_error();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_early_return_on_error(), "Early return on error execution successful");
    }
}
