//! Browser tab management module
//! Handles tab operations, navigation history, and tab state

use crate::dom::Document;
use crate::error_unified::OxideResult;
use crate::web_engine::{BrowserState, NavigationEntry, PerformanceMetrics, SecurityLevel};
use std::collections::VecDeque;
use std::time::{Duration, SystemTime};

/// Browser tab representing a single web page
#[derive(Debug, Clone)]
pub struct BrowserTab {
    pub id: u32,
    pub title: String,
    pub url: String,
    pub content: Option<Document>,
    pub history: TabHistory,
    pub is_loading: bool,
    pub load_error: Option<String>,
    pub last_loaded: SystemTime,
    pub performance_metrics: PerformanceMetrics,
}

/// Tab navigation history
#[derive(Debug, Clone)]
pub struct TabHistory {
    pub entries: VecDeque<NavigationEntry>,
    pub current_index: usize,
}

impl BrowserTab {
    /// Create a new browser tab
    pub fn new(id: u32) -> Self {
        BrowserTab {
            id,
            title: "New Tab".to_string(),
            url: "about:blank".to_string(),
            content: None,
            history: TabHistory {
                entries: VecDeque::from(vec![NavigationEntry {
                    url: "about:blank".to_string(),
                    title: "New Tab".to_string(),
                    timestamp: SystemTime::now(),
                    security_level: SecurityLevel::Trusted,
                    load_time: Duration::from_millis(0),
                    document_hash: "blank".to_string(),
                }]),
                current_index: 0,
            },
            is_loading: false,
            load_error: None,
            last_loaded: SystemTime::now(),
            performance_metrics: PerformanceMetrics {
                page_load_time: None,
                render_time: None,
                memory_usage: 0,
                dom_size: 0,
                resource_count: 0,
                cache_hit_rate: 0.0,
            },
        }
    }

    ///{ Load a URL in this tab
    pub fn load_url(&mut self, url: String) -> OxideResult<()> {
        self.is_loading = true;
        self.load_error = None;

        // Simulate loading
        self.url = url.clone();
        self.title = "Loading...".to_string();
        self.is_loading = false;
        self.last_loaded = SystemTime::now();

        // Update navigation history
        let navigation_entry = NavigationEntry {
            url: url.clone(),
            title: "Loaded Page".to_string(),
            timestamp: SystemTime::now(),
            security_level: SecurityLevel::Secure,
            load_time: Duration::from_millis(100),
            document_hash: "hash_placeholder".to_string(),
        };

        self.history.entries.push_back(navigation_entry);
        self.history.current_index = self.history.entries.len() - 1;

        println!("✅ Tab {} loaded: {}", self.id, url);

        Ok(())
    }

    /// Navigate back in history
    pub fn navigate_back(&mut self) -> OxideResult<bool> {
        if self.history.current_index > 0 {
            self.history.current_index -= 1;
            let entry = &self.history.entries[self.history.current_index];
            self.url = entry.url.clone();
            self.title = entry.title.clone();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Navigate forward in history
    pub fn navigate_forward(&mut self) -> OxideResult<bool> {
        if self.history.current_index < self.history.entries.len() - 1 {
            self.history.current_index += 1;
            let entry = &self.history.entries[self.history.current_index];
            self.url = entry.url.clone();
            self.title = entry.title.clone();
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Check if can navigate back
    pub fn can_navigate_back(&self) -> bool {
        self.history.current_index > 0
    }

    /// Check if can navigate forward
    pub fn can_navigate_forward(&self) -> bool {
        self.history.current_index < self.history.entries.len() - 1
    }

    /// Get current navigation entry
    pub fn current_entry(&self) -> Option<&NavigationEntry> {
        self.history.entries.get(self.history.current_index)
    }

    /// Get history entries for display
    pub fn get_history_entries(&self) -> Vec<&NavigationEntry> {
        self.history.entries.iter().collect()
    }
}
