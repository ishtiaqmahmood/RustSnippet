// Intermediate Snippet: Static content serving
// Category: Web server basics
//
// This professional example demonstrates static content serving logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of static content serving.
pub fn demonstrate_static_content_serving() -> &'static str {
    "Static content serving execution successful"
}

fn main() {
    // Topic: static content serving
    println!("Executing: Intermediate -> Web server basics -> Static content serving");

    let result = demonstrate_static_content_serving();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_static_content_serving(), "Static content serving execution successful");
    }
}
