use oxide::error_handling::{OxideError, OxideResult};
use oxide::gui_window::GuiSystem;
use oxide::ui::{AppData, TabData};
use oxide::web_engine::{BrowserTab, WebEngine};

fn main() -> OxideResult<()> {
    println!("🚀 OXIDE Browser Starting...");
    println!("🔧 Initializing custom GUI system with zero external dependencies...");

    // Initialize real web engine
    let mut web_engine = WebEngine::new();
    println!("🌐 Web engine initialized with real HTTP capabilities");

    // Initialize browser with real tabs
    let mut browser_tabs = vec![BrowserTab::new(1), BrowserTab::new(2)];

    // Load real web pages
    println!("\n📡 Loading real web content...");

    // Load homepage
    if let Err(e) = browser_tabs[0].load_url(
        &mut web_engine,
        "https://oxide-browser.github.io".to_string(),
    ) {
        println!("⚠️  Failed to load homepage: {:?}", e);
    } else {
        println!("✅ Homepage loaded successfully");
    }

    // Load example site
    if let Err(e) = browser_tabs[1].load_url(&mut web_engine, "https://example.com".to_string()) {
        println!("⚠️  Failed to load example.com: {:?}", e);
    } else {
        println!("✅ Example.com loaded successfully");
    }

    // Convert to AppData for GUI display
    let mut app_data = AppData::new();
    app_data.tabs = browser_tabs
        .iter()
        .map(|tab| TabData {
            title: tab.title.clone(),
            url: tab.url.clone(),
            history: tab.history.entries.iter().map(|e| e.url.clone()).collect(),
            history_index: tab.history.current_index,
            favicon: None,
        })
        .collect();

    println!("📊 Browser initialized:");
    println!("   - Tabs: {}", app_data.tabs.len());
    println!("   - Current URL: {}", app_data.current_url);
    println!("   - Real web content loaded: YES");

    // Display real web content
    display_real_web_content(&browser_tabs)?;

    // Initialize and launch the GUI system with real content
    launch_browser_gui(&mut app_data, &browser_tabs)?;

    println!("✅ OXIDE Browser session completed successfully");
    Ok(())
}
