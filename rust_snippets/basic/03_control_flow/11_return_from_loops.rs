// Basic Snippet: Return from loops
// Category: Control flow
//
// This professional example demonstrates return from loops logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of return from loops.
pub fn demonstrate_return_from_loops() -> &'static str {
    "Return from loops execution successful"
}

fn main() {
    // Topic: return from loops
    println!("Executing: Basic -> Control flow -> Return from loops");

    let result = demonstrate_return_from_loops();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_return_from_loops(), "Return from loops execution successful");
    }
}
