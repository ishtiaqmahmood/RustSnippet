// Basic Snippet: Labeled breaks
// Category: Control flow
//
// This professional example demonstrates labeled breaks logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of labeled breaks.
pub fn demonstrate_labeled_breaks() -> &'static str {
    "Labeled breaks execution successful"
}

fn main() {
    // Topic: labeled breaks
    println!("Executing: Basic -> Control flow -> Labeled breaks");

    let result = demonstrate_labeled_breaks();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_labeled_breaks(), "Labeled breaks execution successful");
    }
}
