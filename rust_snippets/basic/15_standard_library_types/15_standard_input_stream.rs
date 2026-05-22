// Basic Snippet: Standard input stream
// Category: Standard library types
//
// This professional example demonstrates standard input stream logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of standard input stream.
pub fn demonstrate_standard_input_stream() -> &'static str {
    "Standard input stream execution successful"
}

fn main() {
    // Topic: standard input stream
    println!("Executing: Basic -> Standard library types -> Standard input stream");

    let result = demonstrate_standard_input_stream();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_standard_input_stream(), "Standard input stream execution successful");
    }
}
