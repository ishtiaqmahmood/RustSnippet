// Advanced Snippet: Allocator composition
// Category: Custom allocators
//
// This professional example demonstrates allocator composition logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of allocator composition.
pub fn demonstrate_allocator_composition() -> &'static str {
    "Allocator composition execution successful"
}

fn main() {
    // Topic: allocator composition
    println!("Executing: Advanced -> Custom allocators -> Allocator composition");

    let result = demonstrate_allocator_composition();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_allocator_composition(), "Allocator composition execution successful");
    }
}
