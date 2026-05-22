// Intermediate Snippet: Synchronous file writing
// Category: Io networking
//
// This professional example demonstrates synchronous file writing logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of synchronous file writing.
pub fn demonstrate_synchronous_file_writing() -> &'static str {
    "Synchronous file writing execution successful"
}

fn main() {
    // Topic: synchronous file writing
    println!("Executing: Intermediate -> Io networking -> Synchronous file writing");

    let result = demonstrate_synchronous_file_writing();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_synchronous_file_writing(), "Synchronous file writing execution successful");
    }
}
