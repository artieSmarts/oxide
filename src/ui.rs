#[cfg(feature = "custom_ui")]
use crate::ui_framework::*;
#[cfg(feature = "custom_ui")]
use druid::{Data, Lens};

#[cfg(not(feature = "custom_ui"))]
use druid::widget::{Button, Flex, Label, TextBox, WidgetExt};
#[cfg(not(feature = "custom_ui"))]
use druid::{Data, Lens, Widget};
use std::sync::Arc;

// AppData represents the shared state of the application
#[derive(Clone, Data, Lens)]
pub struct AppData {
    pub current_url: String,
    pub tabs: Arc<Vec<TabData>>,
    pub current_tab: usize,
}

// TabData represents the state of a single tab
#[derive(Clone, Data, Lens)]
pub struct TabData {
    pub title: String,
    pub url: String,
    pub history: Arc<Vec<String>>,
    pub history_index: usize,
}

// Placeholder widget for content area
#[cfg(feature = "custom_ui")]
fn content_area() -> impl Widget<AppData> {
    Label::new(|data: &AppData| {
        data.tabs.get(data.current_tab).map_or("No tab".to_string(), |tab| format!("Content for: {}", tab.url))
    })
    .center()
    .fix_size(800.0, 600.0)
    .background(Color::WHITE)
}

#[cfg(not(feature = "custom_ui"))]
fn content_area() -> impl Widget<AppData> {
    Label::new(|data: &AppData, _env: &_| {
        data.tabs.get(data.current_tab).map_or("No tab".to_string(), |tab| format!("Content for: {}", tab.url))
    })
    .center()
    .fix_size(800.0, 600.0)
    .background(druid::Color::WHITE)
}

// Toolbar with navigation buttons and address bar
#[cfg(feature = "custom_ui")]
fn toolbar() -> impl Widget<AppData> {
    let current_url_lens = Lens::new(
        |data: &AppData| data.current_url.clone(),
        |data: &mut AppData, value: String| data.current_url = value,
    );
    Flex::row()
        .with_child(
            Button::new("←")
                .on_click(|ctx, data| {
                    if let Some(tab) = Arc::make_mut(&mut data.tabs).get_mut(data.current_tab) {
                        if tab.history_index > 0 {
                            tab.history_index -= 1;
                            tab.url = tab.history[tab.history_index].clone();
                            data.current_url = tab.url.clone();
                        }
                    }
                    ctx.data_changed = true;
                })
        )
        .with_spacer(10.0)
        .with_child(
            Button::new("→")
                .on_click(|ctx, data| {
                    if let Some(tab) = Arc::make_mut(&mut data.tabs).get_mut(data.current_tab) {
                        if tab.history_index < tab.history.len() - 1 {
                            tab.history_index += 1;
                            tab.url = tab.history[tab.history_index].clone();
                            data.current_url = tab.url.clone();
                        }
                    }
                    ctx.data_changed = true;
                })
        )
        .with_spacer(10.0)
        .with_child(
            Button::new("↻")
                .on_click(|_ctx, _data| {
                    // Reload logic (placeholder)
                    println!("Reload clicked");
                })
        )
        .with_spacer(20.0)
        .with_flex_child(
            TextBox::new()
                .with_placeholder("Enter URL...")
                .lens(current_url_lens)
                .expand_width(),
            1.0
        )
        .with_spacer(10.0)
        .with_child(Button::new("Go").on_click(|ctx, data| {
            if let Some(tab) = Arc::make_mut(&mut data.tabs).get_mut(data.current_tab) {
                tab.url = data.current_url.clone();
                if tab.history_index < tab.history.len() - 1 {
                    tab.history = Arc::new(tab.history[..=tab.history_index].to_vec());
                }
                Arc::make_mut(&mut tab.history).push(data.current_url.clone());
                tab.history_index = tab.history.len() - 1;
                tab.title = format!("Tab {}", data.current_tab + 1); // Placeholder title
            }
            ctx.data_changed = true;
        }))
        .with_spacer(10.0)
        .with_child(Button::new("+").on_click(|ctx, data| {
            let new_tab = TabData {
                title: format!("Tab {}", data.tabs.len() + 1),
                url: "about:blank".to_string(),
                history: Arc::new(vec!["about:blank".to_string()]),
                history_index: 0,
            };
            Arc::make_mut(&mut data.tabs).push(new_tab);
            data.current_tab = data.tabs.len() - 1;
            data.current_url = "about:blank".to_string();
            ctx.data_changed = true;
        }))
}

#[cfg(not(feature = "custom_ui"))]
fn toolbar() -> impl Widget<AppData> {
    Flex::row()
        .with_child(
            Button::new("←")
                .on_click(|_ctx, data: &mut AppData, _env| {
                    if let Some(tab) = Arc::make_mut(&mut data.tabs).get_mut(data.current_tab) {
                        if tab.history_index > 0 {
                            tab.history_index -= 1;
                            tab.url = tab.history[tab.history_index].clone();
                            data.current_url = tab.url.clone();
                        }
                    }
                })
        )
        .with_spacer(10.0)
        .with_child(
            Button::new("→")
                .on_click(|_ctx, data: &mut AppData, _env| {
                    if let Some(tab) = Arc::make_mut(&mut data.tabs).get_mut(data.current_tab) {
                        if tab.history_index < tab.history.len() - 1 {
                            tab.history_index += 1;
                            tab.url = tab.history[tab.history_index].clone();
                            data.current_url = tab.url.clone();
                        }
                    }
                })
        )
        .with_spacer(10.0)
        .with_child(
            Button::new("↻")
                .on_click(|_ctx, _data: &mut AppData, _env| {
                    // Reload logic (placeholder)
                    println!("Reload clicked");
                })
        )
        .with_spacer(20.0)
        .with_flex_child(
            TextBox::new()
                .with_placeholder("Enter URL...")
                .lens(AppData::current_url)
                .expand_width(),
            1.0
        )
        .with_spacer(10.0)
        .with_child(Button::new("Go").on_click(|_ctx, data: &mut AppData, _env| {
            if let Some(tab) = Arc::make_mut(&mut data.tabs).get_mut(data.current_tab) {
                tab.url = data.current_url.clone();
                if tab.history_index < tab.history.len() - 1 {
                    tab.history = Arc::new(tab.history[..=tab.history_index].to_vec());
                }
                Arc::make_mut(&mut tab.history).push(data.current_url.clone());
                tab.history_index = tab.history.len() - 1;
                tab.title = format!("Tab {}", data.current_tab + 1); // Placeholder title
            }
        }))
        .with_spacer(10.0)
        .with_child(Button::new("+").on_click(|_ctx, data: &mut AppData, _env| {
            let new_tab = TabData {
                title: format!("Tab {}", data.tabs.len() + 1),
                url: "about:blank".to_string(),
                history: Arc::new(vec!["about:blank".to_string()]),
                history_index: 0,
            };
            Arc::make_mut(&mut data.tabs).push(new_tab);
            data.current_tab = data.tabs.len() - 1;
            data.current_url = "about:blank".to_string();
        }))
}

// Tab bar for managing tabs
#[cfg(feature = "custom_ui")]
fn tab_bar() -> impl Widget<AppData> {
    // Basic tab display - for simplicity, just labels
    Flex::row()
        .with_child(Label::new(|data: &AppData| {
            data.tabs.iter().enumerate().map(|(i, tab)| {
                if i == data.current_tab {
                    format!("[{}]", tab.title)
                } else {
                    format!(" {} ", tab.title)
                }
            }).collect::<Vec<_>>().join(" | ")
        }))
        .background(Color::rgb8(200, 200, 200))
        .fix_height(30.0)
}

#[cfg(not(feature = "custom_ui"))]
fn tab_bar() -> impl Widget<AppData> {
    // Basic tab display - for simplicity, just labels
    Flex::row()
        .with_child(Label::new(|data: &AppData, _env: &_| {
            data.tabs.iter().enumerate().map(|(i, tab)| {
                if i == data.current_tab {
                    format!("[{}]", tab.title)
                } else {
                    format!(" {} ", tab.title)
                }
            }).collect::<Vec<_>>().join(" | ")
        }))
        .background(druid::Color::rgb8(200, 200, 200))
        .fix_height(30.0)
}

// Main UI layout
#[cfg(feature = "custom_ui")]
pub fn build_ui() -> impl Widget<AppData> {
    Flex::column()
        .with_child(toolbar())
        .with_child(tab_bar())
        .with_flex_child(content_area(), 1.0)
}

#[cfg(not(feature = "custom_ui"))]
pub fn build_ui() -> impl Widget<AppData> {
    Flex::column()
        .with_child(toolbar())
        .with_child(tab_bar())
        .with_flex_child(content_area(), 1.0)
}

