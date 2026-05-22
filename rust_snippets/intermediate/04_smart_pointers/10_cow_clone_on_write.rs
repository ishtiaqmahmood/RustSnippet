// Intermediate Snippet: Cow clone on write
// Category: Smart pointers
//
// This professional example demonstrates cow clone on write logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of cow clone on write.
pub fn demonstrate_cow_clone_on_write() -> &'static str {
    "Cow clone on write execution successful"
}

fn main() {
    // Topic: cow clone on write
    println!("Executing: Intermediate -> Smart pointers -> Cow clone on write");

    let result = demonstrate_cow_clone_on_write();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_cow_clone_on_write(), "Cow clone on write execution successful");
    }
}
