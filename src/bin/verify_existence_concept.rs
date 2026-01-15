use oxide::universal_model_sciences_knowledge_graph::SciencesKnowledgeGraph;

fn main() {
    eprintln!("=== Verifying Existence Concept ===");

    // Create the knowledge graph
    let kg = SciencesKnowledgeGraph::new();
    eprintln!("Knowledge graph created");

    // Try to retrieve the Existence concept
    let existence_id = "/2/100:100:100:100:100:100:100:100:100:100:100:100:100/100//0/100/17/0/N";

    match kg.get_concept(existence_id) {
        Some(concept) => {
            eprintln!("✓ Existence concept found!");
            eprintln!("  Base word: {}", concept.metadata.base_word);
            eprintln!("  Importance: {}", concept.metadata.importance_rank);
            eprintln!("  Knowledge types count: {}", concept.knowledge_types.len());
            eprintln!(
                "  Primary papers: {}",
                concept.research_foundation.primary_papers.len()
            );
            eprintln!("  Cross-references: {}", concept.cross_references.len());
            eprintln!(
                "  Consensus level: {}",
                concept.research_foundation.consensus_level
            );

            println!("\n✅ SUCCESS: Existence concept verified");
            println!("Concept ID: {}", existence_id);
            println!("Knowledge Types: {}", concept.knowledge_types.len());
            println!(
                "Research Papers: {}",
                concept.research_foundation.primary_papers.join(", ")
            );
        }
        None => {
            eprintln!("✗ ERROR: Existence concept not found!");
            std::process::exit(1);
        }
    }
}
