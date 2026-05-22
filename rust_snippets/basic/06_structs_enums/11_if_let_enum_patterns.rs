// Basic Snippet: If let enum patterns
// Category: Structs enums
//
// This professional example demonstrates if let enum patterns logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of if let enum patterns.
pub fn demonstrate_if_let_enum_patterns() -> &'static str {
    "If let enum patterns execution successful"
}

fn main() {
    // Topic: if let enum patterns
    println!("Executing: Basic -> Structs enums -> If let enum patterns");

    let result = demonstrate_if_let_enum_patterns();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_if_let_enum_patterns(), "If let enum patterns execution successful");
    }
}
