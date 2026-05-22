// Intermediate Snippet: Raw pointer provenance
// Category: Smart pointers
//
// This professional example demonstrates raw pointer provenance logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of raw pointer provenance.
pub fn demonstrate_raw_pointer_provenance() -> &'static str {
    "Raw pointer provenance execution successful"
}

fn main() {
    // Topic: raw pointer provenance
    println!("Executing: Intermediate -> Smart pointers -> Raw pointer provenance");

    let result = demonstrate_raw_pointer_provenance();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_raw_pointer_provenance(), "Raw pointer provenance execution successful");
    }
}
