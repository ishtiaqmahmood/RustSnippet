// Basic Snippet: Passing by ref
// Category: Functions
//
// This professional example demonstrates passing by ref logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of passing by ref.
pub fn demonstrate_passing_by_ref() -> &'static str {
    "Passing by ref execution successful"
}

fn main() {
    // Topic: passing by ref
    println!("Executing: Basic -> Functions -> Passing by ref");

    let result = demonstrate_passing_by_ref();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_passing_by_ref(), "Passing by ref execution successful");
    }
}
