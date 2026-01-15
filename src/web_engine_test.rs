//! Simple test for web_engine modular structure

use crate::web_engine::{WebEngine, BrowserState, PerformanceOptimizer};

fn main() {
    println!("🧪 Testing WebEngine modular structure...");
    
    // Test basic WebEngine creation
    match WebEngine::new() {
        Ok(engine) => {
            println!("✅ WebEngine created successfully");
            let state = engine.get_browser_state();
            println!("✅ Browser state retrieved: {} documents loaded", 
                     state.current_document.is_some() as usize);
        }
        Err(e) => {
            println!("❌ WebEngine creation failed: {:?}", e);
            return;
        }
    }
    
    println!("🎉 All web_engine modular tests passed!");
}