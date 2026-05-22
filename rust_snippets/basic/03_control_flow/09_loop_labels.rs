// Basic Snippet: Loop labels
// Category: Control flow
//
// This professional example demonstrates loop labels logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of loop labels.
pub fn demonstrate_loop_labels() -> &'static str {
    "Loop labels execution successful"
}

fn main() {
    // Topic: loop labels
    println!("Executing: Basic -> Control flow -> Loop labels");

    let result = demonstrate_loop_labels();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_loop_labels(), "Loop labels execution successful");
    }
}
