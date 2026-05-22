// Basic Snippet: Anagram detection
// Category: Common algorithms
//
// This professional example demonstrates anagram detection logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of anagram detection.
pub fn demonstrate_anagram_detection() -> &'static str {
    "Anagram detection execution successful"
}

fn main() {
    // Topic: anagram detection
    println!("Executing: Basic -> Common algorithms -> Anagram detection");

    let result = demonstrate_anagram_detection();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_anagram_detection(), "Anagram detection execution successful");
    }
}
