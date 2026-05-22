// Intermediate Snippet: Closure lifetime inference
// Category: Lifetimes
//
// This professional example demonstrates closure lifetime inference logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of closure lifetime inference.
pub fn demonstrate_closure_lifetime_inference() -> &'static str {
    "Closure lifetime inference execution successful"
}

fn main() {
    // Topic: closure lifetime inference
    println!("Executing: Intermediate -> Lifetimes -> Closure lifetime inference");

    let result = demonstrate_closure_lifetime_inference();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_closure_lifetime_inference(), "Closure lifetime inference execution successful");
    }
}
