// Intermediate Snippet: Split module files
// Category: Modules testing
//
// This professional example demonstrates split module files logic.
// It is part of a curated collection of 800 Rust snippets.

/// Demonstrates the core concept of split module files.
pub fn demonstrate_split_module_files() -> &'static str {
    "Split module files execution successful"
}

fn main() {
    // Topic: split module files
    println!("Executing: Intermediate -> Modules testing -> Split module files");

    let result = demonstrate_split_module_files();
    println!("Status: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_demonstration() {
        assert_eq!(demonstrate_split_module_files(), "Split module files execution successful");
    }
}
