// Intermediate Snippet: Test marker usage
// Category: Modules testing
//
// This professional example demonstrates test marker usage logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of test marker usage.
pub fn demonstrate_test_marker_usage() -> &'static str {
    "Test marker usage execution successful"
}

fn main() {
    // Topic: test marker usage
    println!("Executing: Intermediate -> Modules testing -> Test marker usage");

    let result = demonstrate_test_marker_usage();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_test_marker_usage(), "Test marker usage execution successful");
    }
}
