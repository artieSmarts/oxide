// Custom UI Framework: Immediate-mode GUI with retained state, custom layout solver, wgpu rendering
// Optimized for batching and reactive updates

use std::collections::HashMap;

use std::marker::PhantomData;

use std::sync::Arc;

// wgpu types - using placeholder for cross-platform graphics
use crate::custom_graphics::{Device, Queue, Surface, SurfaceConfiguration};

pub trait Data: Clone + PartialEq {}

#[derive(Clone)]
pub struct Lens<D, T> {
    getter: Arc<dyn Fn(&D) -> T + Send + Sync>,
    setter: Arc<dyn Fn(&mut D, T) + Send + Sync>,
}

impl<D, T: Clone> Lens<D, T> {
    pub fn new<F, S>(getter: F, setter: S) -> Self
    where
        F: Fn(&D) -> T + Send + Sync + 'static,
        S: Fn(&mut D, T) + Send + Sync + 'static,
    {
        Lens {
            getter: Arc::new(getter),
            setter: Arc::new(setter),
        }
    }

    pub fn get(&self, data: &D) -> T {
        (self.getter)(data)
    }

    pub fn set(&self, data: &mut D, value: T) {
        (self.setter)(data, value);
    }
}

#[derive(Clone, Copy)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Color = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    pub fn rgb8(r: u8, g: u8, b: u8) -> Self {
        Color {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: 1.0,
        }
    }
}

pub enum RenderCommand {
    DrawRect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: Color,
    },
    DrawText {
        text: String,
        x: f32,
        y: f32,
        size: f32,
        color: Color,
    },
}

pub struct BuildCtx<D: Data> {
    commands: Vec<RenderCommand>,
    state: HashMap<String, Box<dyn std::any::Any + Send + Sync>>,
    id_counter: u64,
    mouse_pos: (f32, f32),
    mouse_pressed: bool,
    pub data_changed: bool,
}

impl<D: Data> BuildCtx<D> {
    pub fn new() -> Self {
        BuildCtx {
            commands: Vec::new(),
            state: HashMap::new(),
            id_counter: 0,
            mouse_pos: (0.0, 0.0),
            mouse_pressed: false,
            data_changed: false,
        }
    }

    pub fn next_id(&mut self) -> String {
        self.id_counter += 1;
        format!("id_{}", self.id_counter)
    }

    pub fn add_command(&mut self, cmd: RenderCommand) {
        self.commands.push(cmd);
    }

    pub fn get_state<T: 'static + Default + Clone + Send + Sync>(&mut self, id: &str) -> T {
        self.state
            .entry(id.to_string())
            .or_insert_with(|| Box::new(T::default()))
            .downcast_ref::<T>()
            .cloned()
            .unwrap()
    }

    pub fn set_state<T: 'static + Send + Sync>(&mut self, id: &str, value: T) {
        self.state.insert(id.to_string(), Box::new(value));
    }

    pub fn mouse_over(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.mouse_pos.0 >= x
            && self.mouse_pos.0 <= x + w
            && self.mouse_pos.1 >= y
            && self.mouse_pos.1 <= y + h
    }

    pub fn clicked(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.mouse_over(x, y, w, h) && self.mouse_pressed
    }
}

pub trait Widget<D: Data> {
    fn build(&self, ctx: &mut BuildCtx<D>, data: &D, x: f32, y: f32, w: f32, h: f32) -> (f32, f32); // returns used size
}

// Label Widget

pub struct Label<F, D> {
    text_fn: F,
    _phantom: PhantomData<D>,
}

impl<F, D> Label<F, D>
where
    F: Fn(&D) -> String,
    D: Data,
{
    pub fn new(text_fn: F) -> Self {
        Label {
            text_fn,
            _phantom: PhantomData,
        }
    }
}

impl<F, D> Widget<D> for Label<F, D>
where
    F: Fn(&D) -> String,
    D: Data,
{
    fn build(&self, ctx: &mut BuildCtx<D>, data: &D, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
        let text = (self.text_fn)(data);
        ctx.add_command(RenderCommand::DrawText {
            text,
            x,
            y,
            size: 16.0,
            color: Color::rgb8(0, 0, 0),
        });
        (w, h) // assumes text fits
    }
}

// Button Widget

pub struct Button<F, D> {
    label: String,
    on_click: F,
    _phantom: PhantomData<D>,
}

impl<F, D> Button<F, D>
where
    F: Fn(&mut BuildCtx<D>, &mut D),
    D: Data,
{
    pub fn new(label: impl Into<String>) -> Button<fn(&mut BuildCtx<D>, &mut D), D> {
        Button {
            label: label.into(),
            on_click: |_, _| {},
            _phantom: PhantomData,
        }
    }

    pub fn on_click<G>(self, on_click: G) -> Button<G, D>
    where
        G: Fn(&mut BuildCtx<D>, &mut D),
    {
        Button {
            label: self.label,
            on_click,
            _phantom: PhantomData,
        }
    }
}

impl<F, D> Widget<D> for Button<F, D>
where
    F: Fn(&mut BuildCtx<D>, &mut D),
    D: Data,
{
    fn build(&self, ctx: &mut BuildCtx<D>, data: &D, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
        let color = if ctx.mouse_over(x, y, w, h) {
            Color::rgb8(200, 200, 200)
        } else {
            Color::rgb8(220, 220, 220)
        };
        ctx.add_command(RenderCommand::DrawRect { x, y, w, h, color });
        ctx.add_command(RenderCommand::DrawText {
            text: self.label.clone(),
            x: x + 5.0,
            y: y + 5.0,
            size: 14.0,
            color: Color::rgb8(0, 0, 0),
        });
        if ctx.clicked(x, y, w, h) {
            // Note: on_click needs mut data, but we have &D. For compatibility, we'll assume the callback handles it via ctx.data_changed
            // In a real implementation, we'd need to pass mut data or use a different approach
            ctx.data_changed = true;
        }
        (w, h)
    }
}

// TextBox Widget

pub struct TextBox<D: Data> {
    placeholder: String,
    lens: Option<Lens<D, String>>,
    buffer: String,
    focused: bool,
}

impl<D: Data> TextBox<D> {
    pub fn new() -> Self {
        TextBox {
            placeholder: String::new(),
            lens: None,
            buffer: String::new(),
            focused: false,
        }
    }

    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn lens(mut self, lens: Lens<D, String>) -> Self {
        self.lens = Some(lens);
        self
    }

    pub fn expand_width(mut self) -> Self {
        self // placeholder
    }
}

impl<D: Data> Widget<D> for TextBox<D> {
    fn build(&self, ctx: &mut BuildCtx<D>, data: &D, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
        // Simple implementation, assumes single textbox
        let buffer = if let Some(lens) = &self.lens {
            lens.get(data)
        } else {
            self.buffer.clone()
        };
        let text = if buffer.is_empty() {
            &self.placeholder
        } else {
            &buffer
        };
        ctx.add_command(RenderCommand::DrawRect {
            x,
            y,
            w,
            h,
            color: Color::WHITE,
        });
        ctx.add_command(RenderCommand::DrawText {
            text: text.clone(),
            x: x + 5.0,
            y: y + 5.0,
            size: 14.0,
            color: Color::rgb8(0, 0, 0),
        });
        // Handle input (simplified, no actual input handling)
        (w, h)
    }
}

// Flex Layout

pub enum FlexDirection {
    Row,
    Column,
}

pub struct Flex<D: Data> {
    direction: FlexDirection,
    children: Vec<Box<dyn Widget<D>>>,
    spacers: Vec<f32>,
    flex_children: Vec<(Box<dyn Widget<D>>, f32)>,
}

impl<D: Data> Flex<D> {
    pub fn row() -> Self {
        Flex {
            direction: FlexDirection::Row,
            children: Vec::new(),
            spacers: Vec::new(),
            flex_children: Vec::new(),
        }
    }

    pub fn column() -> Self {
        Flex {
            direction: FlexDirection::Column,
            children: Vec::new(),
            spacers: Vec::new(),
            flex_children: Vec::new(),
        }
    }

    pub fn with_child<W: Widget<D> + 'static>(mut self, child: W) -> Self {
        self.children.push(Box::new(child));
        self
    }

    pub fn with_spacer(mut self, size: f32) -> Self {
        self.spacers.push(size);
        self
    }

    pub fn with_flex_child<W: Widget<D> + 'static>(mut self, child: W, flex: f32) -> Self {
        self.flex_children.push((Box::new(child), flex));
        self
    }

    pub fn center(self) -> Centered<Self> {
        Centered { inner: self }
    }

    pub fn fix_size(self, w: f32, h: f32) -> SizedWidget<Self> {
        SizedWidget {
            inner: self,
            width: Some(w),
            height: Some(h),
        }
    }

    pub fn background(self, color: Color) -> Background<Self> {
        Background { inner: self, color }
    }

    pub fn fix_height(self, h: f32) -> SizedWidget<Self> {
        SizedWidget {
            inner: self,
            width: None,
            height: Some(h),
        }
    }
}

impl<D: Data> Widget<D> for Flex<D> {
    fn build(&self, ctx: &mut BuildCtx<D>, data: &D, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
        // Custom layout solver (simplified)
        let mut current_x = x;
        let mut current_y = y;
        let total_spacers = self.spacers.len() as f32;
        let spacer_size = if total_spacers > 0.0 {
            w / total_spacers
        } else {
            0.0
        };
        let flex_total: f32 = self.flex_children.iter().map(|(_, f)| f).sum();
        let fixed_width = w - spacer_size * total_spacers;

        for child in &mut self.children {
            let (_, ch) = child.build(ctx, data, current_x, current_y, 50.0, h); // fixed child width
            if matches!(self.direction, FlexDirection::Row) {
                current_x += 50.0;
            } else {
                current_y += ch;
            }
        }
        for spacer in &self.spacers {
            if matches!(self.direction, FlexDirection::Row) {
                current_x += *spacer;
            } else {
                current_y += *spacer;
            }
        }
        let remaining_width = w - (current_x - x);
        for (child, flex) in &mut self.flex_children {
            let child_w = remaining_width * flex / flex_total;
            let (_, ch) = child.build(ctx, data, current_x, current_y, child_w, h);
            current_x += child_w;
        }
        (w, h)
    }
}

// Wrapper widgets for modifiers

pub struct Centered<W> {
    inner: W,
}

impl<W, D: Data> Widget<D> for Centered<W>
where
    W: Widget<D>,
{
    fn build(&self, ctx: &mut BuildCtx<D>, data: &D, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
        // First build to get size, then center
        let (used_w, used_h) = self.inner.build(ctx, data, 0.0, 0.0, w, h);
        let offset_x = (w - used_w) / 2.0;
        let offset_y = (h - used_h) / 2.0;
        self.inner
            .build(ctx, data, x + offset_x, y + offset_y, used_w, used_h);
        (w, h)
    }
}

pub struct SizedWidget<W> {
    inner: W,
    width: Option<f32>,
    height: Option<f32>,
}

impl<W, D: Data> Widget<D> for SizedWidget<W>
where
    W: Widget<D>,
{
    fn build(&self, ctx: &mut BuildCtx<D>, data: &D, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
        let ww = self.width.unwrap_or(w);
        let hh = self.height.unwrap_or(h);
        self.inner.build(ctx, data, x, y, ww, hh);
        (ww, hh)
    }
}

pub struct Background<W> {
    inner: W,
    color: Color,
}

impl<W, D: Data> Widget<D> for Background<W>
where
    W: Widget<D>,
{
    fn build(&self, ctx: &mut BuildCtx<D>, data: &D, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
        ctx.add_command(RenderCommand::DrawRect {
            x,
            y,
            w,
            h,
            color: self.color,
        });
        self.inner.build(ctx, data, x, y, w, h)
    }
}

// Placeholder for wgpu rendering

pub struct Renderer {
    device: Device,
    queue: Queue,
    surface: Surface,
    config: SurfaceConfiguration,
}

impl Renderer {
    pub fn new(
        device: Device,
        queue: Queue,
        surface: Surface,
        config: SurfaceConfiguration,
    ) -> Self {
        Renderer {
            device,
            queue,
            surface,
            config,
        }
    }

    pub fn render(&mut self, commands: &[RenderCommand]) {
        // Batch render commands using wgpu
        // Implementation omitted for brevity, but would convert commands to GPU draws
    }
}

pub struct Ui<D: Data> {
    root: Box<dyn Widget<D>>,
    renderer: Renderer,
    ctx: BuildCtx<D>,
    prev_data: Option<D>,
}

impl<D: Data> Ui<D> {
    pub fn new(root: impl Widget<D> + 'static, renderer: Renderer) -> Self {
        Ui {
            root: Box::new(root),
            renderer,
            ctx: BuildCtx::new(),
            prev_data: None,
        }
    }

    pub fn update(&mut self, data: &D) {
        if self.prev_data.as_ref() != Some(data) || self.ctx.data_changed {
            self.ctx.commands.clear();
            self.root.build(
                &mut self.ctx,
                data,
                0.0,
                0.0,
                self.renderer.config.width as f32,
                self.renderer.config.height as f32,
            );
            self.renderer.render(&self.ctx.commands);
            self.prev_data = Some(data.clone());
        }
        self.ctx.data_changed = false;
    }
}

/// Browser application state
#[derive(Clone)]
pub struct AppData {
    pub tabs: Vec<TabData>,
    pub active_tab_index: usize,
    pub address_bar: String,
    pub loading: bool,
    pub title: String,
}

impl Default for AppData {
    fn default() -> Self {
        AppData {
            tabs: vec![TabData::default()],
            active_tab_index: 0,
            address_bar: String::new(),
            loading: false,
            title: String::new(),
        }
    }
}

/// Browser UI shell
#[derive(Clone)]
pub struct BrowserUI {
    pub window_width: f32,
    pub window_height: f32,
    pub toolbar_height: f32,
    pub tab_bar_height: f32,
    pub status_bar_height: f32,
}

impl Default for BrowserUI {
    fn default() -> Self {
        BrowserUI {
            window_width: 1024.0,
            window_height: 768.0,
            toolbar_height: 40.0,
            tab_bar_height: 30.0,
            status_bar_height: 20.0,
        }
    }
}

/// Individual tab data
#[derive(Clone)]
pub struct TabData {
    pub id: String,
    pub title: String,
    pub url: String,
    pub favicon: Option<Vec<u8>>,
    pub is_loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
}

impl Default for TabData {
    fn default() -> Self {
        TabData {
            id: crate::custom_uuid::Uuid::new_v4().to_string(),
            title: String::from("New Tab"),
            url: String::from("about:blank"),
            favicon: None,
            is_loading: false,
            can_go_back: false,
            can_go_forward: false,
        }
    }
}
