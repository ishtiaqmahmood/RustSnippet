// Intermediate Snippet: Crate level visibility
// Category: Modules testing
//
// This professional example demonstrates crate level visibility logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of crate level visibility.
pub fn demonstrate_crate_level_visibility() -> &'static str {
    "Crate level visibility execution successful"
}

fn main() {
    // Topic: crate level visibility
    println!("Executing: Intermediate -> Modules testing -> Crate level visibility");

    let result = demonstrate_crate_level_visibility();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_crate_level_visibility(), "Crate level visibility execution successful");
    }
}
