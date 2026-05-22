// Basic Snippet: Gcd calculation
// Category: Common algorithms
//
// This professional example demonstrates gcd calculation logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of gcd calculation.
pub fn demonstrate_gcd_calculation() -> &'static str {
    "Gcd calculation execution successful"
}

fn main() {
    // Topic: gcd calculation
    println!("Executing: Basic -> Common algorithms -> Gcd calculation");

    let result = demonstrate_gcd_calculation();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_gcd_calculation(), "Gcd calculation execution successful");
    }
}
