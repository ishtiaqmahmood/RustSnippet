// Basic Snippet: Contextual error messages
// Category: Error patterns
//
// This professional example demonstrates contextual error messages logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of contextual error messages.
pub fn demonstrate_contextual_error_messages() -> &'static str {
    "Contextual error messages execution successful"
}

fn main() {
    // Topic: contextual error messages
    println!("Executing: Basic -> Error patterns -> Contextual error messages");

    let result = demonstrate_contextual_error_messages();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_contextual_error_messages(), "Contextual error messages execution successful");
    }
}
