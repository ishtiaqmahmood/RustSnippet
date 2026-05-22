// Basic Snippet: Standard output stream
// Category: Standard library types
//
// This professional example demonstrates standard output stream logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of standard output stream.
pub fn demonstrate_standard_output_stream() -> &'static str {
    "Standard output stream execution successful"
}

fn main() {
    // Topic: standard output stream
    println!("Executing: Basic -> Standard library types -> Standard output stream");

    let result = demonstrate_standard_output_stream();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_standard_output_stream(), "Standard output stream execution successful");
    }
}
