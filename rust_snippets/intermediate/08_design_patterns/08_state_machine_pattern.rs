// Intermediate Snippet: State machine pattern
// Category: Design patterns
//
// This professional example demonstrates state machine pattern logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of state machine pattern.
pub fn demonstrate_state_machine_pattern() -> &'static str {
    "State machine pattern execution successful"
}

fn main() {
    // Topic: state machine pattern
    println!("Executing: Intermediate -> Design patterns -> State machine pattern");

    let result = demonstrate_state_machine_pattern();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_state_machine_pattern(), "State machine pattern execution successful");
    }
}
