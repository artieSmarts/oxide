#[cfg(test)]
mod tests {
    use crate::ai_assistant_integrated::NarrativeStyle;
    use crate::first_time_setup::{FirstTimeSetup, SearchDepth, SetupStep};
    use crate::privacy_enforcement_unified::PrivacyLevel;

    #[test]
    fn test_full_setup_flow() {
        let mut setup = FirstTimeSetup::new();

        // 1. Welcome Step
        assert_eq!(setup.get_data().current_step, SetupStep::Welcome);
        setup.update_data({
            let mut data = setup.get_data().clone();
            data.current_step = FirstTimeSetup::get_next_step(&data.current_step);
            data
        });

        // 2. Privacy Setup
        assert_eq!(setup.get_data().current_step, SetupStep::PrivacySetup);
        setup.update_data({
            let mut data = setup.get_data().clone();
            data.privacy_level = PrivacyLevel::Standard;
            data.config_options.analytics_enabled = true;
            data.current_step = FirstTimeSetup::get_next_step(&data.current_step);
            data
        });

        // 3. Personalization
        assert_eq!(setup.get_data().current_step, SetupStep::Personalization);
        setup.update_data({
            let mut data = setup.get_data().clone();
            data.user_name = "Test User".to_string();
            data.narrative_style = NarrativeStyle::Humorous;
            data.interests = vec!["Coding".to_string(), "AI".to_string()];
            data.current_step = FirstTimeSetup::get_next_step(&data.current_step);
            data
        });

        // 4. AI Introduction
        assert_eq!(setup.get_data().current_step, SetupStep::AiIntroduction);
        setup.update_data({
            let mut data = setup.get_data().clone();
            data.current_step = FirstTimeSetup::get_next_step(&data.current_step);
            data
        });

        // 5. Final Configuration
        assert_eq!(setup.get_data().current_step, SetupStep::FinalConfiguration);
        setup.update_data({
            let mut data = setup.get_data().clone();
            data.config_options.hardware_acceleration = false;
            data.config_options.auto_launch = true;
            data.config_options.search_preferences.search_depth = SearchDepth::Deep;
            data.current_step = FirstTimeSetup::get_next_step(&data.current_step);
            data
        });

        // 6. Completion
        assert_eq!(setup.get_data().current_step, SetupStep::Complete);

        // Verify final state
        let data = setup.get_data();
        assert_eq!(data.user_name, "Test User");
        assert_eq!(data.privacy_level, PrivacyLevel::Standard);
        assert_eq!(data.narrative_style, NarrativeStyle::Humorous);
        assert_eq!(data.interests.len(), 2);
        assert!(!data.config_options.hardware_acceleration);
        assert!(data.config_options.auto_launch);
        assert_eq!(
            data.config_options.search_preferences.search_depth,
            SearchDepth::Deep
        );

        // Verify generated preferences
        let prefs = setup.generate_user_preferences();
        assert_eq!(prefs.preferred_narrative_style, NarrativeStyle::Humorous);
        assert_eq!(prefs.detail_level, 0.9); // Deep = 0.9
        assert_eq!(prefs.preferred_max_bitrate, 4_000_000); // No hardware accel
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        let waker = std::task::Waker::noop();
        let mut cx = std::task::Context::from_waker(&waker);

        let mut future = std::pin::pin!(future);
        match future.poll(&mut cx) {
            std::task::Poll::Ready(val) => val,
            std::task::Poll::Pending => panic!("Future did not complete immediately"),
        }
    }

    #[test]
    fn test_validation_logic() {
        let mut setup = FirstTimeSetup::new();

        // Empty name should fail
        let result = block_on(setup.save_configuration());
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "User name is required");

        // Set name, but no interests
        setup.update_data({
            let mut data = setup.get_data().clone();
            data.user_name = "Valid Name".to_string();
            data
        });
        let result = block_on(setup.save_configuration());
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "At least one interest is required");

        // Set interests
        setup.update_data({
            let mut data = setup.get_data().clone();
            data.interests = vec!["Interest".to_string()];
            data
        });
        let result = block_on(setup.save_configuration());
        assert!(result.is_ok());
    }
}
