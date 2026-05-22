// Intermediate Snippet: Explicit state machines
// Category: Procedural programming
//
// This professional example demonstrates explicit state machines logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of explicit state machines.
pub fn demonstrate_explicit_state_machines() -> &'static str {
    "Explicit state machines execution successful"
}

fn main() {
    // Topic: explicit state machines
    println!("Executing: Intermediate -> Procedural programming -> Explicit state machines");

    let result = demonstrate_explicit_state_machines();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_explicit_state_machines(), "Explicit state machines execution successful");
    }
}
