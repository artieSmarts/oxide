// Minimal main to test if oxide lib loads without crashing

fn main() {
    eprintln!("START: Before any oxide imports");

    // Try progressively importing oxide modules
    eprintln!("Importing oxide...");
    use oxide;
    eprintln!("SUCCESS: oxide imported");

    eprintln!("Program complete");
}
