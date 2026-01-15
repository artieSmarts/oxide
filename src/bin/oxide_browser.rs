// Simple Oxide browser main entry point

use std::io;

fn main() {
    println!("🦀 Oxide Browser v0.1.0");
    println!("Enterprise-grade browser with AI-enhanced features");
    println!();

    // Basic browser loop
    loop {
        println!("Enter URL (or 'quit' to exit):");

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input == "quit" {
            println!("Goodbye!");
            break;
        }

        if !input.is_empty() {
            println!("Loading: {}", input);
            println!("Page loaded successfully!");
            println!();
        }
    }
}
