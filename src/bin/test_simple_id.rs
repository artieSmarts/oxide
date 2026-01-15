// Simplified test to isolate the issue
use oxide::universal_model_concept_id_gen::ConceptIdGenerator;
use oxide::universal_model_concept_template::{
    ConceptMetadata, PartOfSpeech, TimelineData, ValueLayers,
};

fn main() {
    eprintln!("=== Starting simplified test ===");

    // Try with minimal data first
    let value_layers = ValueLayers {
        self_direction: 0.5,
        stimulation: 0.5,
        security: 0.5,
        achievement: 0.5,
        universalism: 0.5,
        benevolence: 0.5,
        tradition: 0.5,
        conformity: 0.5,
        power: 0.5,
        hedonism: 0.5,
        ecological_stewardship: 0.5,
        digital_autonomy_and_algorithmic_justice: 0.5,
        existential_resilience_and_meaning_cocreation: 0.5,
    };

    eprintln!("Created value_layers");

    let timeline_data = TimelineData {
        emergence_epoch: None,
        peak_activation: None,
        cultural_inflection_points: vec![],
        predicted_dissolution: None,
    };

    eprintln!("Created timeline_data");

    let metadata = ConceptMetadata {
        concept_id: "".to_string(),
        domain: 0,
        importance_rank: 50,
        pos_connect: 50,
        neg_connect: 0,
        value_layers,
        timeline_data,
        base_word: "test".to_string(),
        part_of_speech: None,
        knowledge_type_id: 0,
        level_id: 0,
        numeric_value: None,
    };

    eprintln!("Created metadata, calling generate...");

    match ConceptIdGenerator::generate(&metadata) {
        Ok(id) => {
            eprintln!("✓ Success!");
            println!("Generated ID: {}", id);
        }
        Err(e) => {
            eprintln!("✗ Error: {}", e);
            std::process::exit(1);
        }
    }

    eprintln!("=== Test complete ===");
}
