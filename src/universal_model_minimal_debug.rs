use crate::universal_model_concept_template::{TimelineData, ValueLayers};

#[cfg(test)]
mod ultra_minimal_debug {
    use super::*;

    #[test]
    fn test_just_valuelayers() {
        println!("Starting ValueLayers test...");

        let valuelayers = ValueLayers {
            self_direction: 0.7,
            stimulation: 0.5,
            security: 0.8,
            achievement: 0.6,
            universalism: 0.9,
            benevolence: 0.9,
            tradition: 0.6,
            conformity: 0.7,
            power: 0.4,
            hedonism: 0.5,
            ecological_stewardship: 0.9,
            digital_autonomy_and_algorithmic_justice: 0.6,
            existential_resilience_and_meaning_cocreation: 0.8,
        };

        println!("ValueLayers created successfully: {:?}", valuelayers);
    }

    #[test]
    fn test_just_timeline() {
        println!("Starting TimelineData test...");

        let timeline = TimelineData {
            emergence_epoch: Some("test epoch".to_string()),
            peak_activation: None,
            cultural_inflection_points: vec![],
            predicted_dissolution: None,
        };

        println!("TimelineData created successfully: {:?}", timeline);
    }

    #[test]
    fn test_valuelayers_and_timeline() {
        println!("Starting combined test...");

        let valuelayers = ValueLayers {
            self_direction: 0.7,
            stimulation: 0.5,
            security: 0.8,
            achievement: 0.6,
            universalism: 0.9,
            benevolence: 0.9,
            tradition: 0.6,
            conformity: 0.7,
            power: 0.4,
            hedonism: 0.5,
            ecological_stewardship: 0.9,
            digital_autonomy_and_algorithmic_justice: 0.6,
            existential_resilience_and_meaning_cocreation: 0.8,
        };

        let timeline = TimelineData {
            emergence_epoch: Some("test epoch".to_string()),
            peak_activation: None,
            cultural_inflection_points: vec![],
            predicted_dissolution: None,
        };

        println!("Both created successfully");
        println!("ValueLayers: {:?}", valuelayers);
        println!("TimelineData: {:?}", timeline);
    }
}
