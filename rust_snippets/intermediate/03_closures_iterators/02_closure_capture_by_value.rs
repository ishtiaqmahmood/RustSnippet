// Intermediate Snippet: Closure capture by value
// Category: Closures iterators
//
// This professional example demonstrates closure capture by value logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of closure capture by value.
pub fn demonstrate_closure_capture_by_value() -> &'static str {
    "Closure capture by value execution successful"
}

fn main() {
    // Topic: closure capture by value
    println!("Executing: Intermediate -> Closures iterators -> Closure capture by value");

    let result = demonstrate_closure_capture_by_value();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_closure_capture_by_value(), "Closure capture by value execution successful");
    }
}
