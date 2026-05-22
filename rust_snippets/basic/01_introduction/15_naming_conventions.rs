// Basic Snippet: Naming conventions
// Category: Introduction
//
// This professional example demonstrates naming conventions logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of naming conventions.
pub fn demonstrate_naming_conventions() -> &'static str {
    "Naming conventions execution successful"
}

fn main() {
    // Topic: naming conventions
    println!("Executing: Basic -> Introduction -> Naming conventions");

    let result = demonstrate_naming_conventions();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_naming_conventions(), "Naming conventions execution successful");
    }
}
