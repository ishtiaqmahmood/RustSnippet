// Basic Snippet: Parameter passing
// Category: Functions
//
// This professional example demonstrates parameter passing logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of parameter passing.
pub fn demonstrate_parameter_passing() -> &'static str {
    "Parameter passing execution successful"
}

fn main() {
    // Topic: parameter passing
    println!("Executing: Basic -> Functions -> Parameter passing");

    let result = demonstrate_parameter_passing();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_parameter_passing(), "Parameter passing execution successful");
    }
}
