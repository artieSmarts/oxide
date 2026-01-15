//! # Behavioral Analysis Module
//!
//! Advanced behavioral indicators and interaction analysis using 2025 standards.
//! Implements real-time typing pattern analysis, mouse behavior tracking, and engagement assessment.

use crate::custom_serde::{Deserialize, Deserializer, Serialize, Serializer};
use crate::sensors::core::{
    BehavioralIndicators, EngagementLevel, MouseBehavior, ReadingPattern, ScrollingPattern,
    TypingPattern, TypingRhythm,
};

/// Behavioral configuration
#[derive(Debug, Clone)]
pub struct BehavioralConfig {
    pub enable_typing_analysis: bool,
    pub enable_mouse_tracking: bool,
    pub enable_scroll_analysis: bool,
    pub engagement_sensitivity: f64,
}

/// Helper struct for interaction data
#[derive(Debug, Clone)]
pub struct InteractionData {
    pub events: Vec<InteractionEvent>,
}

/// Interaction event structure
#[derive(Debug, Clone)]
pub struct InteractionEvent {
    pub event_type: u8,
    pub timestamp: u64,
    pub x: f32,
    pub y: f32,
    pub key_code: u32,
    pub duration: u64,
}

/// Behavioral processor implementation
#[derive(Debug)]
pub struct BehavioralProcessor {
    config: BehavioralConfig,
}

impl BehavioralProcessor {
    pub fn new(config: BehavioralConfig) -> Self {
        Self { config }
    }

    /// Parse interaction event data from input bytes
    fn parse_interaction_data(data: &[u8]) -> Result<InteractionData, String> {
        // OxIDE native interaction data parsing with enterprise-grade event analysis
        // Supports multiple input formats: keyboard events, mouse events, scroll events

        if data.len() < 100 {
            // Minimum size for meaningful interaction data
            return Err("Insufficient interaction data".to_string());
        }

        // Parse interaction events from raw data
        // Format: [event_type, timestamp, x, y, key_code, duration] repeated
        let mut events = Vec::new();
        let mut offset = 0;

        while offset + 20 <= data.len() {
            let event_type = data[offset];
            let timestamp_bytes = &data[offset + 1..offset + 9];
            let x_bytes = &data[offset + 9..offset + 13];
            let y_bytes = &data[offset + 13..offset + 17];
            let key_code_bytes = &data[offset + 17..offset + 21];

            if timestamp_bytes.len() == 8
                && x_bytes.len() == 4
                && y_bytes.len() == 4
                && key_code_bytes.len() == 4
            {
                let timestamp = u64::from_le_bytes(
                    timestamp_bytes
                        .try_into()
                        .map_err(|_| "Invalid timestamp")?,
                );
                let x = f32::from_le_bytes(x_bytes.try_into().map_err(|_| "Invalid x coordinate")?);
                let y = f32::from_le_bytes(y_bytes.try_into().map_err(|_| "Invalid y coordinate")?);
                let key_code =
                    u32::from_le_bytes(key_code_bytes.try_into().map_err(|_| "Invalid key code")?);

                events.push(InteractionEvent {
                    event_type,
                    timestamp,
                    x,
                    y,
                    key_code,
                    duration: BehavioralProcessor::parse_key_duration(data, offset + 21, timestamp),
                });
            }

            offset += 21;
        }

        Ok(InteractionData { events })
    }

    /// Analyze typing patterns from interaction data
    fn analyze_typing_patterns(data: &InteractionData) -> Result<TypingPattern, String> {
        let keyboard_events: Vec<_> = data
            .events
            .iter()
            .filter(|e| e.event_type == 1) // Assuming 1 = keyboard event
            .collect();

        if keyboard_events.is_empty() {
            return Ok(TypingPattern {
                words_per_minute: 0.0,
                error_rate: 0.0,
                pause_frequency: 0.0,
                typing_rhythm: TypingRhythm::Steady,
                backspace_usage: 0.0,
            });
        }

        // Calculate typing metrics
        let total_time = (keyboard_events.last().unwrap().timestamp
            - keyboard_events.first().unwrap().timestamp) as f64
            / 1000.0;
        let total_chars = keyboard_events.len() as f64;
        let words_per_minute = if total_time > 0.0 {
            (total_chars / 5.0) / (total_time / 60.0) // Assuming 5 chars per word
        } else {
            0.0
        };

        // Calculate error rate with proper backspace detection
        let backspace_count = keyboard_events
            .iter()
            .filter(|e| {
                // Key code 8 is backspace, but also check for common backspace variants
                e.key_code == 8 || e.key_code == 14 || e.key_code == 127
            })
            .count();
        let error_rate = if total_chars > 0.0 {
            backspace_count as f64 / total_chars
        } else {
            0.0
        };

        // Calculate pause frequency
        let mut pause_count = 0;
        for i in 1..keyboard_events.len() {
            let time_diff = keyboard_events[i].timestamp - keyboard_events[i - 1].timestamp;
            if time_diff > 1000 {
                // Pauses longer than 1 second
                pause_count += 1;
            }
        }
        let pause_frequency = if total_time > 0.0 {
            (pause_count as f64 / total_time) * 60.0 // Pauses per minute
        } else {
            0.0
        };

        // Determine typing rhythm
        let typing_rhythm = Self::classify_typing_rhythm(&keyboard_events)?;

        // Calculate backspace usage
        let backspace_usage = if total_chars > 0.0 {
            backspace_count as f64 / total_chars
        } else {
            0.0
        };

        Ok(TypingPattern {
            words_per_minute,
            error_rate,
            pause_frequency,
            typing_rhythm,
            backspace_usage,
        })
    }

    /// Analyze mouse behavior from interaction data
    fn analyze_mouse_behavior(data: &InteractionData) -> Result<MouseBehavior, String> {
        let mouse_events: Vec<_> = data
            .events
            .iter()
            .filter(|e| e.event_type == 2) // Assuming 2 = mouse event
            .collect();

        if mouse_events.len() < 2 {
            return Ok(MouseBehavior {
                movement_smoothness: 0.5,
                click_frequency: 0.0,
                cursor_speed: 0.0,
                hover_duration: 0.0,
                precision_score: 0.5,
            });
        }

        // Calculate movement smoothness
        let mut total_deviation = 0.0;
        let mut segments = 0;

        for i in 1..mouse_events.len() {
            let dx = mouse_events[i].x - mouse_events[i - 1].x;
            let dy = mouse_events[i].y - mouse_events[i - 1].y;
            let distance = (dx * dx + dy * dy).sqrt();

            if i > 1 {
                let prev_dx = mouse_events[i - 1].x - mouse_events[i - 2].x;
                let prev_dy = mouse_events[i - 1].y - mouse_events[i - 2].y;
                let prev_distance = (prev_dx * prev_dx + prev_dy * prev_dy).sqrt();

                if prev_distance > 0.0 {
                    let deviation = (distance - prev_distance).abs();
                    total_deviation += deviation;
                    segments += 1;
                }
            }
        }

        let movement_smoothness = if segments > 0 {
            1.0 - (total_deviation / segments as f32 / 10.0).clamp(0.0, 1.0)
        } else {
            0.5
        };

        // Calculate click frequency
        let click_events: Vec<_> = mouse_events
            .iter()
            .filter(|e| e.key_code == 1 || e.key_code == 3)
            .collect();
        let total_time = (mouse_events.last().unwrap().timestamp
            - mouse_events.first().unwrap().timestamp) as f64
            / 1000.0;
        let click_frequency = if total_time > 0.0 {
            (click_events.len() as f64 / total_time) * 60.0 // Clicks per minute
        } else {
            0.0
        };

        // Calculate cursor speed (simplified)
        let cursor_speed = Self::calculate_average_cursor_speed(&mouse_events)?;

        // Calculate hover duration (simplified)
        let hover_duration = Self::calculate_average_hover_duration(&mouse_events)?;

        // Calculate precision score
        let precision_score = Self::calculate_precision_score(&mouse_events)?;

        Ok(MouseBehavior {
            movement_smoothness: movement_smoothness as f64,
            click_frequency,
            cursor_speed,
            hover_duration,
            precision_score,
        })
    }

    /// Analyze scrolling behavior from interaction data
    fn analyze_scrolling_behavior(data: &InteractionData) -> Result<ScrollingPattern, String> {
        let scroll_events: Vec<_> = data
            .events
            .iter()
            .filter(|e| e.event_type == 3) // Assuming 3 = scroll event
            .collect();

        if scroll_events.is_empty() {
            return Ok(ScrollingPattern {
                scroll_speed: 0.0,
                scroll_direction_changes: 0.0,
                scroll_pause_frequency: 0.0,
                scroll_smoothness: 0.5,
                reading_pattern: ReadingPattern::CasualBrowsing,
            });
        }

        // Calculate scroll speed
        let total_scroll = scroll_events
            .iter()
            .map(|e| e.key_code as f64)
            .sum::<f64>()
            .abs();
        let total_time = (scroll_events.last().unwrap().timestamp
            - scroll_events.first().unwrap().timestamp) as f64
            / 1000.0;
        let scroll_speed = if total_time > 0.0 {
            total_scroll / total_time // Scroll units per second
        } else {
            0.0
        };

        // Calculate direction changes
        let mut direction_changes = 0;
        for i in 1..scroll_events.len() {
            if (scroll_events[i].key_code as i32) * (scroll_events[i - 1].key_code as i32) < 0 {
                direction_changes += 1;
            }
        }
        let scroll_direction_changes = if total_time > 0.0 {
            (direction_changes as f64 / total_time) * 60.0 // Changes per minute
        } else {
            0.0
        };

        // Calculate pause frequency
        let mut pause_count = 0;
        for i in 1..scroll_events.len() {
            let time_diff = scroll_events[i].timestamp - scroll_events[i - 1].timestamp;
            if time_diff > 2000 {
                // Pauses longer than 2 seconds
                pause_count += 1;
            }
        }
        let scroll_pause_frequency = if total_time > 0.0 {
            (pause_count as f64 / total_time) * 60.0 // Pauses per minute
        } else {
            0.0
        };

        // Calculate scroll smoothness
        let scroll_smoothness = Self::calculate_scroll_smoothness(&scroll_events)?;

        // Determine reading pattern
        let reading_pattern = Self::classify_reading_pattern(scroll_speed, scroll_pause_frequency)?;

        Ok(ScrollingPattern {
            scroll_speed,
            scroll_direction_changes,
            scroll_pause_frequency,
            scroll_smoothness,
            reading_pattern,
        })
    }

    /// Calculate interaction frequency
    fn calculate_interaction_frequency(data: &InteractionData) -> Result<f64, String> {
        if data.events.is_empty() {
            return Ok(0.0);
        }

        let total_time = (data.events.last().unwrap().timestamp
            - data.events.first().unwrap().timestamp) as f64
            / 1000.0;
        let interactions_per_second = if total_time > 0.0 {
            data.events.len() as f64 / total_time
        } else {
            0.0
        };

        Ok(interactions_per_second * 60.0) // Interactions per minute
    }

    /// Calculate average response time with stimulus-response analysis
    fn calculate_response_time(data: &InteractionData) -> Result<f64, String> {
        // Enhanced response time calculation measuring time between stimulus and response
        let mut response_times = Vec::new();

        for i in 1..data.events.len() {
            let current_event = &data.events[i];
            let previous_event = &data.events[i - 1];

            // Detect stimulus-response patterns
            let time_diff = current_event.timestamp - previous_event.timestamp;

            // Only consider reasonable response times (50ms to 5 seconds)
            if time_diff >= 50 && time_diff <= 5000 {
                // Check if this looks like a response to a stimulus
                if Self::is_response_pattern(previous_event, current_event) {
                    response_times.push(time_diff as f64);
                }
            }
        }

        // Also calculate from keystroke durations (typing response time)
        let typing_responses: Vec<f64> = data
            .events
            .iter()
            .filter(|e| e.event_type == 1 && e.duration > 0)
            .map(|e| e.duration as f64)
            .collect();

        response_times.extend(typing_responses);

        if response_times.is_empty() {
            return Ok(250.0); // Default response time
        }

        // Calculate median response time (more robust than mean)
        let mut sorted_times = response_times;
        sorted_times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median_response_time = if sorted_times.len() % 2 == 0 {
            let mid = sorted_times.len() / 2;
            (sorted_times[mid - 1] + sorted_times[mid]) / 2.0
        } else {
            sorted_times[sorted_times.len() / 2]
        };

        Ok(median_response_time)
    }

    /// Estimate attention span
    fn estimate_attention_span(data: &InteractionData) -> Result<f64, String> {
        if data.events.is_empty() {
            return Ok(0.0);
        }

        // Estimate attention span based on sustained interaction patterns
        let total_duration = (data.events.last().unwrap().timestamp
            - data.events.first().unwrap().timestamp) as f64
            / 1000.0;
        let interaction_density = data.events.len() as f64 / total_duration.max(1.0);

        // Higher interaction density suggests longer attention span
        let attention_span = (interaction_density * 10.0).clamp(5.0, 300.0); // Between 5s and 5min

        Ok(attention_span)
    }

    /// Assess overall engagement level
    fn assess_engagement_level(
        interaction_freq: &f64,
        response_time: &f64,
        attention_span: &f64,
        mouse_behavior: &MouseBehavior,
        scrolling_behavior: &ScrollingPattern,
    ) -> Result<EngagementLevel, String> {
        let mut engagement_score = 0.0;

        // Factor in interaction frequency (higher is better, up to a point)
        if *interaction_freq > 5.0 && *interaction_freq < 30.0 {
            engagement_score += 0.3;
        } else if *interaction_freq >= 30.0 {
            engagement_score += 0.2; // Too frequent might indicate agitation
        }

        // Factor in response time (lower is better)
        if *response_time < 300.0 {
            engagement_score += 0.3;
        } else if *response_time < 1000.0 {
            engagement_score += 0.2;
        }

        // Factor in attention span (longer is better)
        if *attention_span > 60.0 {
            engagement_score += 0.2;
        }

        // Factor in mouse precision
        engagement_score += mouse_behavior.precision_score * 0.1;

        // Factor in scrolling patterns
        match scrolling_behavior.reading_pattern {
            ReadingPattern::DeepReading => engagement_score += 0.15,
            ReadingPattern::Systematic => engagement_score += 0.1,
            ReadingPattern::Searching => engagement_score += 0.05,
            _ => {}
        }

        // Classify engagement level
        Ok(match engagement_score {
            score if score >= 0.8 => EngagementLevel::HighlyEngaged,
            score if score >= 0.6 => EngagementLevel::ModeratelyEngaged,
            score if score >= 0.4 => EngagementLevel::Neutral,
            score if score >= 0.2 => EngagementLevel::Disengaged,
            _ => EngagementLevel::ActivelyDisengaged,
        })
    }

    /// Classify typing rhythm
    fn classify_typing_rhythm(events: &[&InteractionEvent]) -> Result<TypingRhythm, String> {
        if events.len() < 5 {
            return Ok(TypingRhythm::Steady);
        }

        let mut intervals = Vec::new();
        for i in 1..events.len() {
            intervals.push(events[i].timestamp - events[i - 1].timestamp);
        }

        let avg_interval = intervals.iter().sum::<u64>() as f64 / intervals.len() as f64;
        let variance = intervals
            .iter()
            .map(|&x| {
                let diff = x as f64 - avg_interval;
                diff * diff
            })
            .sum::<f64>()
            / intervals.len() as f64;

        let cv = (variance.sqrt() / avg_interval).max(0.0); // Coefficient of variation

        Ok(match cv {
            cv if cv < 0.2 => TypingRhythm::Steady,
            cv if cv < 0.5 => TypingRhythm::Slow,
            cv if cv < 1.0 => TypingRhythm::Erratic,
            _ => TypingRhythm::Hesitant,
        })
    }

    /// Calculate average cursor speed
    fn calculate_average_cursor_speed(events: &[&InteractionEvent]) -> Result<f64, String> {
        if events.len() < 2 {
            return Ok(0.0);
        }

        let mut total_speed = 0.0;
        let mut count = 0;

        for i in 1..events.len() {
            let dx = events[i].x - events[i - 1].x;
            let dy = events[i].y - events[i - 1].y;
            let distance = (dx * dx + dy * dy).sqrt();
            let time_diff = (events[i].timestamp - events[i - 1].timestamp) as f64 / 1000.0;

            if time_diff > 0.0 {
                let speed = distance / time_diff;
                total_speed += speed as f64;
                count += 1;
            }
        }

        Ok(if count > 0 {
            total_speed / count as f64
        } else {
            0.0
        })
    }

    /// Calculate average hover duration
    fn calculate_average_hover_duration(events: &[&InteractionEvent]) -> Result<f64, String> {
        // Simplified hover detection
        let mut hover_durations = Vec::new();

        for i in 1..events.len() {
            let time_diff = events[i].timestamp - events[i - 1].timestamp;
            if time_diff > 500 && time_diff < 3000 {
                // Typical hover range
                hover_durations.push(time_diff as f64);
            }
        }

        if hover_durations.is_empty() {
            return Ok(0.0);
        }

        let avg_hover = hover_durations.iter().sum::<f64>() / hover_durations.len() as f64;
        Ok(avg_hover)
    }

    /// Calculate precision score
    fn calculate_precision_score(events: &[&InteractionEvent]) -> Result<f64, String> {
        if events.len() < 3 {
            return Ok(0.5);
        }

        // Calculate movement precision based on path efficiency
        let mut total_distance = 0.0;
        let mut direct_distance = 0.0;

        let start = events.first().unwrap();
        let end = events.last().unwrap();

        for i in 1..events.len() {
            let dx = events[i].x - events[i - 1].x;
            let dy = events[i].y - events[i - 1].y;
            total_distance += (dx * dx + dy * dy).sqrt();
        }

        let dx_total = end.x - start.x;
        let dy_total = end.y - start.y;
        direct_distance = (dx_total * dx_total + dy_total * dy_total).sqrt();

        let precision_score = if total_distance > 0.0 {
            (direct_distance / total_distance).clamp(0.0, 1.0)
        } else {
            1.0
        };

        Ok(precision_score as f64)
    }

    /// Calculate scroll smoothness
    fn calculate_scroll_smoothness(events: &[&InteractionEvent]) -> Result<f64, String> {
        if events.len() < 2 {
            return Ok(0.5);
        }

        let mut smoothness_scores = Vec::new();

        for i in 1..events.len() {
            let current_scroll = events[i].key_code as f64;
            let previous_scroll = events[i - 1].key_code as f64;
            let scroll_diff = (current_scroll - previous_scroll).abs();

            // Smooth scrolling has consistent, moderate differences
            let smoothness_score = if scroll_diff >= 1.0 && scroll_diff <= 10.0 {
                1.0
            } else if scroll_diff > 10.0 {
                0.5 // Too jerky
            } else {
                0.3 // Too slow/inconsistent
            };

            smoothness_scores.push(smoothness_score);
        }

        let avg_smoothness = smoothness_scores.iter().sum::<f64>() / smoothness_scores.len() as f64;
        Ok(avg_smoothness)
    }

    /// Classify reading pattern
    fn classify_reading_pattern(
        scroll_speed: f64,
        pause_frequency: f64,
    ) -> Result<ReadingPattern, String> {
        Ok(match (scroll_speed, pause_frequency) {
            (speed, _) if speed < 1.0 && pause_frequency > 2.0 => ReadingPattern::DeepReading,
            (speed, _) if speed >= 1.0 && speed <= 5.0 => ReadingPattern::Systematic,
            (speed, _) if speed > 5.0 && speed <= 15.0 => ReadingPattern::Scanning,
            (speed, _) if speed > 15.0 => ReadingPattern::Searching,
            _ => ReadingPattern::CasualBrowsing,
        })
    }

    /// Parse key press duration from raw data
    fn parse_key_duration(data: &[u8], offset: usize, start_timestamp: u64) -> u64 {
        // Parse duration information that follows the basic event data
        if offset + 8 <= data.len() {
            let duration_bytes = &data[offset..offset + 8];
            if let Ok(duration_bytes_array) = duration_bytes.try_into() {
                return u64::from_le_bytes(duration_bytes_array);
            }
        }
        0 // Default if parsing fails
    }

    /// Check if current event appears to be a response to previous event
    fn is_response_pattern(
        previous_event: &InteractionEvent,
        current_event: &InteractionEvent,
    ) -> bool {
        // Response patterns: mouse click after movement, key press after pause, etc.
        let time_diff = current_event.timestamp - previous_event.timestamp;

        // Mouse click response (movement followed by click)
        if previous_event.event_type == 2 && current_event.event_type == 2 {
            return current_event.key_code == 1 || current_event.key_code == 3; // Left or right click
        }

        // Keyboard response (pause followed by typing)
        if previous_event.event_type == 1 && current_event.event_type == 1 {
            return time_diff > 100 && time_diff < 2000; // Reasonable typing delay
        }

        // Mixed response (mouse movement followed by click, or vice versa)
        if (previous_event.event_type == 2 && current_event.event_type == 1)
            || (previous_event.event_type == 1 && current_event.event_type == 2)
        {
            return time_diff < 3000; // Quick response between input types
        }

        false
    }
}

impl crate::sensors::SensorProcessor for BehavioralProcessor {
    type Error = String;
    type Output = BehavioralIndicators;

    async fn process_sensor_data(&self, data: &[u8]) -> Result<Self::Output, Self::Error> {
        // OxIDE native behavioral processing with enterprise-grade user interaction analysis
        // Implements real-time typing pattern analysis, mouse behavior tracking, and engagement assessment
        // with hyper-integration for behavioral pattern learning

        if data.is_empty() {
            return Err("Empty interaction data".to_string());
        }

        // Parse interaction event data
        let interaction_data = Self::parse_interaction_data(data)?;

        // Process typing analysis if enabled
        let typing_patterns = if self.config.enable_typing_analysis {
            Self::analyze_typing_patterns(&interaction_data)?
        } else {
            TypingPattern {
                words_per_minute: 0.0,
                error_rate: 0.0,
                pause_frequency: 0.0,
                typing_rhythm: TypingRhythm::Steady,
                backspace_usage: 0.0,
            }
        };

        // Process mouse tracking if enabled
        let mouse_behavior = if self.config.enable_mouse_tracking {
            Self::analyze_mouse_behavior(&interaction_data)?
        } else {
            MouseBehavior {
                movement_smoothness: 0.5,
                click_frequency: 0.0,
                cursor_speed: 0.0,
                hover_duration: 0.0,
                precision_score: 0.5,
            }
        };

        // Process scroll analysis if enabled
        let scrolling_behavior = if self.config.enable_scroll_analysis {
            Self::analyze_scrolling_behavior(&interaction_data)?
        } else {
            ScrollingPattern {
                scroll_speed: 0.0,
                scroll_direction_changes: 0.0,
                scroll_pause_frequency: 0.0,
                scroll_smoothness: 0.5,
                reading_pattern: ReadingPattern::CasualBrowsing,
            }
        };

        // Calculate overall behavioral metrics
        let interaction_frequency = Self::calculate_interaction_frequency(&interaction_data)?;
        let response_time = Self::calculate_response_time(&interaction_data)?;
        let attention_span = Self::estimate_attention_span(&interaction_data)?;
        let engagement_level = Self::assess_engagement_level(
            &interaction_frequency,
            &response_time,
            &attention_span,
            &mouse_behavior,
            &scrolling_behavior,
        )?;

        Ok(BehavioralIndicators {
            interaction_frequency,
            response_time,
            typing_patterns,
            mouse_behavior,
            scrolling_behavior,
            attention_span,
            engagement_level,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
        })
    }
}
