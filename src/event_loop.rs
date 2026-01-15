use crate::ai_assistant::AiAssistant;
use crate::custom_tokio::select;
use crate::custom_tokio::sync::{Mutex, mpsc};
use crate::custom_tokio::task;
use crate::dom::{Document, Element, Node};
use crate::js_engine::JsEngine;
use crate::layout::{LayoutBox, compute_layout};
use crate::media::{MediaEvent, MediaManager};
use crate::rendering::{DirtyRegion, RenderCommand, Renderer};
use std::sync::Arc;
// wgpu::Surface - using placeholder for cross-platform graphics
// use wgpu::Surface;

/// Types of events in the event loop
#[derive(Debug)]
pub enum Event {
    UiEvent(UiEvent),
    JsEvent(JsEvent),
    MediaEvent(MediaEvent),
    DomMutation(DomMutation),
}

/// UI events from the browser interface
#[derive(Debug)]
pub enum UiEvent {
    Navigate(String),
    Click { x: f32, y: f32 },
    Scroll { delta: f32 },
}

/// JavaScript execution events
#[derive(Debug)]
pub enum JsEvent {
    ExecuteScript(String),
    CallFunction { name: String, args: Vec<String> },
}

/// DOM mutation events
#[derive(Debug)]
pub enum DomMutation {
    CreateElement {
        tag: String,
        parent_id: usize,
    },
    RemoveElement {
        element_id: usize,
    },
    SetAttribute {
        element_id: usize,
        name: String,
        value: String,
    },
    AppendChild {
        parent_id: usize,
        child: Element,
    },
}

/// Central event loop using Tokio for async coordination
pub struct EventLoop {
    sender: mpsc::UnboundedSender<Event>,
    receiver: mpsc::UnboundedReceiver<Event>,
    js_sender: mpsc::UnboundedSender<JsEvent>,
    js_receiver: mpsc::UnboundedReceiver<JsEvent>,
    js_engine: JsEngine,
    media_manager: MediaManager,
    layout_sender: mpsc::UnboundedSender<Vec<LayoutBox>>,
    render_sender: mpsc::UnboundedSender<Vec<RenderCommand>>,
    ai_assistant: AiAssistant,
    dom: Arc<Mutex<Document>>,
}

impl EventLoop {
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::unbounded_channel();
        let (js_sender, js_receiver) = mpsc::unbounded_channel();
        let (layout_sender, layout_receiver) = mpsc::unbounded_channel::<Vec<LayoutBox>>();
        let (render_sender, render_receiver) = mpsc::unbounded_channel();

        let ai_assistant = AiAssistant::new();
        let media_sender = sender.clone();
        let media_manager = MediaManager::new(media_sender);

        let dom = Arc::new(Mutex::new(Document::new(Element {
            tag_name: "html".to_string(),
            attributes: vec![],
            children: vec![],
        })));

        let js_engine = JsEngine::new();

        // Spawn layout thread (parallel)
        let render_sender_clone = render_sender.clone();
        task::spawn(async move {
            let mut layout_receiver = layout_receiver;
            while let Some(mut boxes) = layout_receiver.recv().await {
                let commands = compute_layout(&mut boxes, 800.0, 600.0);
                if let Err(_) = render_sender_clone.send(commands) {
                    break;
                }
            }
        });

        // Spawn rendering thread (GPU-accelerated)
        task::spawn(async move {
            // Note: Renderer creation requires Surface, which is platform-specific
            // For now, stub the rendering
            let mut render_receiver = render_receiver;
            while let Some(commands) = render_receiver.recv().await {
                // In full impl, create Renderer and render
                println!("Rendering {} commands", commands.len());
            }
        });

        Self {
            sender,
            media_manager,
            ai_assistant,
            receiver,
            js_sender,
            js_receiver,
            js_engine,
            layout_sender,
            render_sender,
            dom,
        }
    }

    /// Send an event to the loop
    pub fn send_event(&self, event: Event) {
        let _ = self.sender.send(event);
    }

    /// Run the event loop
    pub async fn run(mut self) {
        loop {
            let mut rx_fut = Box::pin(self.receiver.recv());
            let mut js_rx_fut = Box::pin(self.js_receiver.recv());

            match crate::custom_tokio::select(&mut rx_fut, &mut js_rx_fut).await {
                Ok(event) => match event {
                    Some(event) => self.handle_event(event).await,
                    None => break,
                },
                Err(js_event) => match js_event {
                    Some(js_event) => self.handle_js_event(js_event).await,
                    None => {}
                },
            }
        }
    }

    async fn handle_ui_event(&self, event: UiEvent) {
        match event {
            UiEvent::Navigate(url) => {
                // Load page, parse HTML, update DOM, trigger layout/render
                println!("Navigating to: {}", url);
            }
            UiEvent::Click { x, y } => {
                // Handle click, possibly trigger JS events
                println!("Click at ({}, {})", x, y);
            }
            UiEvent::Scroll { delta } => {
                // Handle scroll, update rendering
                println!("Scroll delta: {}", delta);
            }
        }
    }

    async fn handle_dom_mutation(&self, mutation: DomMutation) {
        let mut dom = self.dom.lock().await;
        match mutation {
            DomMutation::CreateElement { tag, parent_id } => {
                // Find parent and add element
                // Simplified: assume root
                let element = Element {
                    tag_name: tag,
                    attributes: vec![],
                    children: vec![],
                };
                dom.root.children.push(Node::Element(element));
            }
            DomMutation::RemoveElement { element_id } => {
                // Remove element by id
            }
            DomMutation::SetAttribute {
                element_id,
                name,
                value,
            } => {
                // Set attribute
            }
            DomMutation::AppendChild { parent_id, child } => {
                // Append child
            }
        }
        // After mutation, trigger layout and render
        // For now, send dummy layout boxes
        let boxes = vec![LayoutBox {
            dimensions: crate::layout::Dimensions {
                width: 800.0,
                height: 600.0,
            },
            position: crate::layout::Position { x: 0.0, y: 0.0 },
            style: crate::layout::Style {
                display: crate::layout::DisplayType::Block,
                position: crate::layout::PositionType::Static,
                width: Some(800.0),
                height: Some(600.0),
                margin: 0.0,
                padding: 0.0,
                flex_direction: crate::layout::FlexDirection::Row,
                justify_content: crate::layout::JustifyContent::FlexStart,
                align_items: crate::layout::AlignItems::Stretch,
                grid_template_columns: vec![],
                overflow: crate::layout::Overflow::Visible,
                z_index: 0,
            },
            children: vec![],
        }];
        let _ = self.layout_sender.send(boxes);
    }

    /// Get a reference to the DOM for binding
    pub fn dom(&self) -> Arc<Mutex<Document>> {
        Arc::clone(&self.dom)
    }

    async fn handle_event(&mut self, event: Event) {
        match event {
            Event::UiEvent(ui_event) => {
                self.handle_ui_event(ui_event).await;
            }
            Event::JsEvent(js_event) => {
                self.handle_js_event(js_event).await;
            }
            Event::DomMutation(mutation) => {
                self.handle_dom_mutation(mutation).await;
            }
            Event::MediaEvent(media_event) => {
                self.handle_media_event(media_event).await;
            }
        }
    }

    async fn handle_js_event(&mut self, event: JsEvent) {
        match event {
            JsEvent::ExecuteScript(script) => {
                let result = self.js_engine.execute_script(&script).await;
                match result {
                    Ok(val) => println!("JS result: {:?}", val),
                    Err(e) => eprintln!("JS error: {:?}", e),
                }
            }
            JsEvent::CallFunction { .. } => {
                // Implement function calls
            }
        }
    }

    async fn handle_media_event(&self, event: MediaEvent) {
        println!("Debug: Handling media event: {:?}", event);
        match event {
            MediaEvent::VoiceCommand(command) => {
                // Forward to AI assistant for processing
                println!("Voice command received: {}", command);
                // In a full implementation, this would send to AI assistant
            }
            MediaEvent::VisualCommand(command) => {
                // Forward to AI assistant for processing
                println!("Visual command received: {}", command);
                // In a full implementation, this would send to AI assistant
            }
            MediaEvent::AudioError(error) => {
                eprintln!("Audio error: {}", error);
            }
            MediaEvent::VideoError(error) => {
                eprintln!("Video error: {}", error);
            }
        }
    }

    /// Get JS sender for external JS execution
    pub fn js_sender(&self) -> mpsc::UnboundedSender<JsEvent> {
        self.js_sender.clone()
    }
}
