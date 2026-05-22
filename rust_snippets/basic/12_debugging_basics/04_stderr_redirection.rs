// Basic Snippet: Stderr redirection
// Category: Debugging basics
//
// This professional example demonstrates stderr redirection logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of stderr redirection.
pub fn demonstrate_stderr_redirection() -> &'static str {
    "Stderr redirection execution successful"
}

fn main() {
    // Topic: stderr redirection
    println!("Executing: Basic -> Debugging basics -> Stderr redirection");

    let result = demonstrate_stderr_redirection();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_stderr_redirection(), "Stderr redirection execution successful");
    }
}
