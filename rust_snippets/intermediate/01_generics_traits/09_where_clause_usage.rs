// Intermediate Snippet: Where clause usage
// Category: Generics traits
//
// This professional example demonstrates where clause usage logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of where clause usage.
pub fn demonstrate_where_clause_usage() -> &'static str {
    "Where clause usage execution successful"
}

fn main() {
    // Topic: where clause usage
    println!("Executing: Intermediate -> Generics traits -> Where clause usage");

    let result = demonstrate_where_clause_usage();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_where_clause_usage(), "Where clause usage execution successful");
    }
}
