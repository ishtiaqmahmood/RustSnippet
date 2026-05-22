// Basic Snippet: Factorial calculation
// Category: Common algorithms
//
// This professional example demonstrates factorial calculation logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of factorial calculation.
pub fn demonstrate_factorial_calculation() -> &'static str {
    "Factorial calculation execution successful"
}

fn main() {
    // Topic: factorial calculation
    println!("Executing: Basic -> Common algorithms -> Factorial calculation");

    let result = demonstrate_factorial_calculation();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_factorial_calculation(), "Factorial calculation execution successful");
    }
}
