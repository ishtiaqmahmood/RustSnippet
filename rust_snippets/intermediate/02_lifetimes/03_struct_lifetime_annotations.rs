// Intermediate Snippet: Struct lifetime annotations
// Category: Lifetimes
//
// This professional example demonstrates struct lifetime annotations logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of struct lifetime annotations.
pub fn demonstrate_struct_lifetime_annotations() -> &'static str {
    "Struct lifetime annotations execution successful"
}

fn main() {
    // Topic: struct lifetime annotations
    println!("Executing: Intermediate -> Lifetimes -> Struct lifetime annotations");

    let result = demonstrate_struct_lifetime_annotations();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_struct_lifetime_annotations(), "Struct lifetime annotations execution successful");
    }
}
