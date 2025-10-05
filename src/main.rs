use druid::AppLauncher;
use oxide::ui::{AppData, TabData, build_ui};

fn main() {
    let initial_tab = TabData {
        title: "Tab 1".to_string(),
        url: "about:blank".to_string(),
        history: std::sync::Arc::new(vec!["about:blank".to_string()]),
        history_index: 0,
    };

    let initial_data = AppData {
        current_url: "about:blank".to_string(),
        tabs: std::sync::Arc::new(vec![initial_tab]),
        current_tab: 0,
    };

    let main_window = druid::WindowDesc::new(build_ui())
        .title("Oxide Browser")
        .window_size((1024.0, 768.0));

    AppLauncher::with_window(main_window)
        .launch(initial_data)
        .expect("Failed to launch application");
}
