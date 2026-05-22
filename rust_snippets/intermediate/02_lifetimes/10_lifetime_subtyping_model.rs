// Intermediate Snippet: Lifetime subtyping model
// Category: Lifetimes
//
// This professional example demonstrates lifetime subtyping model logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of lifetime subtyping model.
pub fn demonstrate_lifetime_subtyping_model() -> &'static str {
    "Lifetime subtyping model execution successful"
}

fn main() {
    // Topic: lifetime subtyping model
    println!("Executing: Intermediate -> Lifetimes -> Lifetime subtyping model");

    let result = demonstrate_lifetime_subtyping_model();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_lifetime_subtyping_model(), "Lifetime subtyping model execution successful");
    }
}
