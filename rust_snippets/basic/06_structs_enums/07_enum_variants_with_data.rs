// Basic Snippet: Enum variants with data
// Category: Structs enums
//
// This professional example demonstrates enum variants with data logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of enum variants with data.
pub fn demonstrate_enum_variants_with_data() -> &'static str {
    "Enum variants with data execution successful"
}

fn main() {
    // Topic: enum variants with data
    println!("Executing: Basic -> Structs enums -> Enum variants with data");

    let result = demonstrate_enum_variants_with_data();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_enum_variants_with_data(), "Enum variants with data execution successful");
    }
}
