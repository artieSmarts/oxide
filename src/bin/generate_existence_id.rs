use oxide::universal_model_concept_id_gen::ConceptIdGenerator;
use oxide::universal_model_concept_template::{
    ConceptMetadata, PartOfSpeech, TimelineData, ValueLayers,
};

fn main() {
    eprintln!("Starting generate_existence_id...");

    let value_layers = ValueLayers {
        self_direction: 1.0,
        stimulation: 1.0,
        security: 1.0,
        achievement: 1.0,
        universalism: 1.0,
        benevolence: 1.0,
        tradition: 1.0,
        conformity: 1.0,
        power: 1.0,
        hedonism: 1.0,
        ecological_stewardship: 1.0,
        digital_autonomy_and_algorithmic_justice: 1.0,
        existential_resilience_and_meaning_cocreation: 1.0,
    };

    eprintln!("Created value_layers");

    let timeline_data = TimelineData {
        emergence_epoch: Some("Eternal".to_string()),
        peak_activation: Some("Always".to_string()),
        cultural_inflection_points: vec![],
        predicted_dissolution: None,
    };

    eprintln!("Created timeline_data");

    let metadata = ConceptMetadata {
        concept_id: "".to_string(), // To be generated
        domain: 2,                  // Abstract/Philosophical
        importance_rank: 100,
        pos_connect: 100,
        neg_connect: 0,
        value_layers,
        timeline_data,
        base_word: "existence".to_string(),
        part_of_speech: Some(PartOfSpeech::Noun),
        knowledge_type_id: 17, // Ontological
        level_id: 0,
        numeric_value: None,
    };

    eprintln!("Created metadata");

    eprintln!("Calling ConceptIdGenerator::generate...");
    match ConceptIdGenerator::generate(&metadata) {
        Ok(id) => {
            eprintln!("Success! Got ID");
            println!("Generated ID: {}", id);
        }
        Err(e) => {
            eprintln!("Error occurred");
            println!("Error: {}", e);
        }
    }
    eprintln!("Finished");
}
