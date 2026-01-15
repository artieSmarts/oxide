/// Simple test to debug segmentation fault
#[cfg(test)]
mod simple_tests {
    use super::*;
    use crate::universal_model_triangle_example::{
        ConceptMetadata, PartOfSpeech, TimelineData, ValueLayers,
    };

    #[test]
    fn test_basic_concept_creation() {
        println!("Starting basic concept creation test...");

        let metadata = ConceptMetadata {
            concept_id: "test_id".to_string(),
            domain: 1,
            importance_rank: 90,
            pos_connect: 85,
            neg_connect: 15,
            value_layers: ValueLayers {
                self_direction: 0.8,
                stimulation: 0.6,
                security: 0.7,
                achievement: 0.9,
                universalism: 0.85,
                benevolence: 0.8,
                tradition: 0.5,
                conformity: 0.6,
                power: 0.3,
                hedonism: 0.4,
                ecological_stewardship: 0.85,
                digital_autonomy_and_algorithmic_justice: 0.75,
                existential_resilience_and_meaning_cocreation: 0.8,
            },
            timeline_data: TimelineData {
                emergence_epoch: Some("Test epoch".to_string()),
                peak_activation: None,
                cultural_inflection_points: vec![],
                predicted_dissolution: None,
            },
            base_word: "test".to_string(),
            part_of_speech: Some(PartOfSpeech::Noun),
            knowledge_type_id: 11,
            level_id: 0,
            numeric_value: Some(42.0),
        };

        println!("ConceptMetadata created successfully");

        // Test ID generation
        let result = crate::universal_model_concept_id_gen::ConceptIdGenerator::generate(&metadata);
        println!("ID generation result: {:?}", result);

        assert!(result.is_ok());
        let generated_id = result.unwrap();
        assert!(generated_id.starts_with("/1/"));
        println!("Test passed - no segmentation fault");
    }

    #[test]
    fn test_simple_kg_creation() {
        println!("Starting simple KG creation test...");

        // This should work without initialization
        let kg = crate::universal_model_sciences_knowledge_graph::SciencesKnowledgeGraph::new();
        println!("Knowledge graph created successfully");

        let mass_id = "/1/70:55:82:68:96:95:65:71:40:52:98:63:85/89/12/98/11/0/2.99e-26";
        let concept = kg.get_concept(mass_id);
        println!("Concept retrieval result: {:?}", concept.is_some());

        assert!(concept.is_some());
        println!("Simple test passed");
    }
}
