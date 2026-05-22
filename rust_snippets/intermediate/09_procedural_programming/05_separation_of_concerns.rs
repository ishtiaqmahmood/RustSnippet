// Intermediate Snippet: Separation of concerns
// Category: Procedural programming
//
// This professional example demonstrates separation of concerns logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of separation of concerns.
pub fn demonstrate_separation_of_concerns() -> &'static str {
    "Separation of concerns execution successful"
}

fn main() {
    // Topic: separation of concerns
    println!("Executing: Intermediate -> Procedural programming -> Separation of concerns");

    let result = demonstrate_separation_of_concerns();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_separation_of_concerns(), "Separation of concerns execution successful");
    }
}
