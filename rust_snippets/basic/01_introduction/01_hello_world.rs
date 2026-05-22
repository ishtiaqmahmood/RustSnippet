// Basic Snippet: Hello world
// Category: Introduction
//
// This professional example demonstrates hello world logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of hello world.
pub fn demonstrate_hello_world() -> &'static str {
    "Hello world execution successful"
}

fn main() {
    // Topic: hello world
    println!("Executing: Basic -> Introduction -> Hello world");

    let result = demonstrate_hello_world();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_hello_world(), "Hello world execution successful");
    }
}
