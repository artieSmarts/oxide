use std::collections::HashSet;

use crate::custom_graphics::{
    Adapter, BufferUsages, CompositeAlphaMode, Device, DeviceDescriptor, Features, Instance,
    InstanceDescriptor, Limits, PowerPreference, PresentMode, Queue, RequestAdapterOptions,
    Surface, SurfaceCapabilities, SurfaceConfiguration, TextureFormat, TextureUsages,
};

pub mod additional_types;

pub use additional_types::{
    BlendMode, ColorValue, Rectangle, RenderInfo, TextRenderInfo, Transform,
};

/// OXIDE layout and rendering types
/// Zero-dependency rendering infrastructure

/// Represents box spacing (margin, padding, border)
#[derive(Debug, Clone, PartialEq)]
pub struct BoxSpacing {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl Default for BoxSpacing {
    fn default() -> Self {
        BoxSpacing {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        }
    }
}

/// Represents dimensions (width and height)
#[derive(Debug, Clone, PartialEq)]
pub struct Dimensions {
    pub width: f32,
    pub height: f32,
}

impl Default for Dimensions {
    fn default() -> Self {
        Dimensions {
            width: 0.0,
            height: 0.0,
        }
    }
}

/// Represents a 2D position (x, y coordinates)
#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Default for Position {
    fn default() -> Self {
        Position { x: 0.0, y: 0.0 }
    }
}

/// Represents layout information for a box
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutInfo {
    pub position: Position,
    pub dimensions: Dimensions,
    pub margin: BoxSpacing,
    pub padding: BoxSpacing,
    pub border: BoxSpacing,
}

/// Represents a render box in the layout tree
#[derive(Debug, Clone, PartialEq)]
pub struct RenderBox {
    pub layout: LayoutInfo,
    pub children: Vec<RenderBox>,
    pub element_id: Option<String>,
}

impl Default for RenderBox {
    fn default() -> Self {
        RenderBox {
            layout: LayoutInfo {
                position: Position::default(),
                dimensions: Dimensions::default(),
                margin: BoxSpacing::default(),
                padding: BoxSpacing::default(),
                border: BoxSpacing::default(),
            },
            children: Vec::new(),
            element_id: None,
        }
    }
}

/// Represents the layout tree structure
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutTree {
    pub root: RenderBox,
    pub viewport: Dimensions,
}

impl Default for LayoutTree {
    fn default() -> Self {
        LayoutTree {
            root: RenderBox::default(),
            viewport: Dimensions::default(),
        }
    }
}

/// Represents a render command.
#[derive(Debug, Clone)]
pub enum RenderCommand {
    DrawRect {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: [f32; 4],
    },
    DrawText {
        x: f32,
        y: f32,
        text: String,
        font_size: f32,
    },
    UpdateUniforms {
        data: Vec<u8>,
    },
    Draw {
        vertex_count: u32,
        instance_count: u32,
    },
}

/// Trait for render operations - allows dynamic dispatch for different renderers
pub trait RendererTrait: Send + Sync {
    fn submit_command(
        &self,
        command: RenderCommand,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    fn present(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}

/// Represents a dirty region for incremental rendering.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DirtyRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// The rendering pipeline orchestrator
pub struct RenderingPipeline;

impl RenderingPipeline {
    pub fn new() -> Self {
        RenderingPipeline
    }

    pub fn layout(&mut self, _tree: &mut LayoutTree) {
        // Layout computation placeholder
    }

    pub fn render(&self, _tree: &LayoutTree, _commands: &mut Vec<RenderCommand>) {
        // Render commands generation placeholder
    }
}

impl Default for RenderingPipeline {
    fn default() -> Self {
        RenderingPipeline::new()
    }
}

/// The rendering engine using OXIDE's custom graphics layer.
pub struct Renderer<'a> {
    device: Device,
    queue: Queue,
    surface: Surface,
    config: SurfaceConfiguration,
    dirty_regions: HashSet<DirtyRegion>,
}

impl<'a> Renderer<'a> {
    pub fn new(surface: Surface) -> Self {
        let instance = unsafe { Instance::new(InstanceDescriptor::default()) }.unwrap();
        let adapter = unsafe {
            instance.request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
        }
        .unwrap();

        let (device, queue) = unsafe {
            adapter.request_device(&DeviceDescriptor {
                label: None,
                features: Features::empty(),
                limits: Limits::default(),
            })
        }
        .unwrap();

        let capabilities = surface.get_capabilities();
        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: capabilities.formats[0],
            width: surface.width,
            height: surface.height,
            present_mode: PresentMode::Fifo,
            alpha_mode: CompositeAlphaMode::Opaque,
        };

        unsafe { surface.configure(&device, &config) };

        Renderer {
            device,
            queue,
            surface,
            config,
            dirty_regions: HashSet::new(),
        }
    }

    /// Marks a region as dirty for incremental rendering.
    pub fn mark_dirty(&mut self, region: DirtyRegion) {
        self.dirty_regions.insert(region);
    }

    /// Renders the commands incrementally, only updating dirty regions.
    pub fn render_incremental(&mut self, commands: &[RenderCommand]) {
        if self.dirty_regions.is_empty() {
            return;
        }

        commands.iter().for_each(|cmd| match cmd {
            RenderCommand::DrawRect { .. } => {
                println!("GPU: Drawing rect with shader");
            }
            RenderCommand::DrawText { .. } => {
                println!("GPU: Drawing text with shader");
            }
            RenderCommand::UpdateUniforms { .. } => {
                println!("GPU: Updating uniforms");
            }
            RenderCommand::Draw { .. } => {
                println!("GPU: Drawing vertices");
            }
        });

        self.dirty_regions.clear();
    }

    /// Full render (fallback).
    pub fn render_full(&self, _commands: &[RenderCommand]) {
        println!("Full render using OXIDE graphics");
    }
}
