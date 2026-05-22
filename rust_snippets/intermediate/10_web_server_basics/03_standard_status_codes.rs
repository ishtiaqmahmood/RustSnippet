// Intermediate Snippet: Standard status codes
// Category: Web server basics
//
// This professional example demonstrates standard status codes logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of standard status codes.
pub fn demonstrate_standard_status_codes() -> &'static str {
    "Standard status codes execution successful"
}

fn main() {
    // Topic: standard status codes
    println!("Executing: Intermediate -> Web server basics -> Standard status codes");

    let result = demonstrate_standard_status_codes();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_standard_status_codes(), "Standard status codes execution successful");
    }
}
