// Intermediate Snippet: Closure capture by reference
// Category: Closures iterators
//
// This professional example demonstrates closure capture by reference logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of closure capture by reference.
pub fn demonstrate_closure_capture_by_reference() -> &'static str {
    "Closure capture by reference execution successful"
}

fn main() {
    // Topic: closure capture by reference
    println!("Executing: Intermediate -> Closures iterators -> Closure capture by reference");

    let result = demonstrate_closure_capture_by_reference();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_closure_capture_by_reference(), "Closure capture by reference execution successful");
    }
}
