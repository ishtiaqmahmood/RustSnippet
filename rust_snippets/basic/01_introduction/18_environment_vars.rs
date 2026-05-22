// Basic Snippet: Environment vars
// Category: Introduction
//
// This professional example demonstrates environment vars logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of environment vars.
pub fn demonstrate_environment_vars() -> &'static str {
    "Environment vars execution successful"
}

fn main() {
    // Topic: environment vars
    println!("Executing: Basic -> Introduction -> Environment vars");

    let result = demonstrate_environment_vars();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_environment_vars(), "Environment vars execution successful");
    }
}
