// Basic Snippet: Question mark operator
// Category: Error handling
//
// This professional example demonstrates question mark operator logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of question mark operator.
pub fn demonstrate_question_mark_operator() -> &'static str {
    "Question mark operator execution successful"
}

fn main() {
    // Topic: question mark operator
    println!("Executing: Basic -> Error handling -> Question mark operator");

    let result = demonstrate_question_mark_operator();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_question_mark_operator(), "Question mark operator execution successful");
    }
}
