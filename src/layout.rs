use rayon::prelude::*;
use crate::rendering::RenderCommand;

/// Represents dimensions with width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dimensions {
    pub width: f32,
    pub height: f32,
}

/// Represents a position with x and y coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

/// Represents the style properties for layout.
#[derive(Debug, Clone, PartialEq)]
pub struct Style {
    pub display: DisplayType,
    pub position: PositionType,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub margin: f32,
    pub padding: f32,
    pub flex_direction: FlexDirection,
    pub justify_content: JustifyContent,
    pub align_items: AlignItems,
    pub grid_template_columns: Vec<GridTrack>,
    pub overflow: Overflow,
    pub z_index: i32,
}

/// Display type for layout.
#[derive(Debug, Clone, PartialEq)]
pub enum DisplayType {
    Block,
    Inline,
    Flex,
    Grid,
    None,
}

/// Position type.
#[derive(Debug, Clone, PartialEq)]
pub enum PositionType {
    Static,
    Relative,
    Absolute,
}

/// Flex direction.
#[derive(Debug, Clone, PartialEq)]
pub enum FlexDirection {
    Row,
    Column,
}

/// Justify content for flex.
#[derive(Debug, Clone, PartialEq)]
pub enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
}

/// Align items for flex.
#[derive(Debug, Clone, PartialEq)]
pub enum AlignItems {
    FlexStart,
    FlexEnd,
    Center,
    Stretch,
}

/// Grid track for basic grid.
#[derive(Debug, Clone, PartialEq)]
pub enum GridTrack {
    Auto,
    Fr(f32), // fraction
    Px(f32),
}

/// Overflow handling.
#[derive(Debug, Clone, PartialEq)]
pub enum Overflow {
    Visible,
    Hidden,
    Scroll,
    Auto,
}

/// A layout box representing a DOM element in the layout tree.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutBox {
    pub dimensions: Dimensions,
    pub position: Position,
    pub style: Style,
    pub children: Vec<LayoutBox>,
}

/// Computes the layout for a vector of layout boxes in parallel using Rayon, feeding display lists.
pub fn compute_layout(boxes: &mut [LayoutBox], viewport_width: f32, viewport_height: f32) -> Vec<RenderCommand> {
    boxes.par_iter_mut().for_each(|layout_box| {
        compute_box_layout(layout_box, viewport_width, viewport_height);
    });

    // Generate display list
    generate_display_list(boxes)
}

/// Computes the layout for a single box and its children.
fn compute_box_layout(layout_box: &mut LayoutBox, viewport_width: f32, viewport_height: f32) {
    // Constraint resolution: resolve widths and heights
    resolve_constraints(layout_box, viewport_width, viewport_height);

    match layout_box.style.display {
        DisplayType::Block => layout_block(layout_box),
        DisplayType::Flex => layout_flex(layout_box),
        DisplayType::Grid => layout_grid(layout_box),
        DisplayType::Inline => layout_inline(layout_box),
        DisplayType::None => {},
    }

    // Handle positioning
    apply_positioning(layout_box);

    // Handle overflow
    apply_overflow(layout_box);
}

/// Resolves constraints for width and height.
fn resolve_constraints(layout_box: &mut LayoutBox, viewport_width: f32, viewport_height: f32) {
    layout_box.dimensions.width = layout_box.style.width.unwrap_or(viewport_width);
    layout_box.dimensions.height = layout_box.style.height.unwrap_or(0.0); // Will be set by children
}

/// Layout for block elements.
fn layout_block(layout_box: &mut LayoutBox) {
    let mut y_offset = layout_box.style.padding;
    for child in &mut layout_box.children {
        child.position.y = y_offset;
        child.position.x = layout_box.style.padding;
        compute_box_layout(child, layout_box.dimensions.width, layout_box.dimensions.height);
        y_offset += child.dimensions.height + layout_box.style.margin;
    }
    layout_box.dimensions.height = y_offset + layout_box.style.padding;
}

/// Layout for flex containers.
fn layout_flex(layout_box: &mut LayoutBox) {
    let is_row = matches!(layout_box.style.flex_direction, FlexDirection::Row);
    let main_axis = if is_row { layout_box.dimensions.width } else { layout_box.dimensions.height };
    let cross_axis = if is_row { layout_box.dimensions.height } else { layout_box.dimensions.width };

    // Compute children sizes
    layout_box.children.par_iter_mut().for_each(|child| {
        compute_box_layout(child, main_axis, cross_axis);
    });

    // Justify content
    let total_main = layout_box.children.iter().map(|c| if is_row { c.dimensions.width } else { c.dimensions.height }).sum::<f32>();
    let space = main_axis - total_main;
    let mut offset = 0.0;

    match layout_box.style.justify_content {
        JustifyContent::FlexStart => {},
        JustifyContent::FlexEnd => offset = space,
        JustifyContent::Center => offset = space / 2.0,
        JustifyContent::SpaceBetween => {
            if layout_box.children.len() > 1 {
                let gap = space / (layout_box.children.len() - 1) as f32;
                for (i, child) in layout_box.children.iter_mut().enumerate() {
                    if is_row {
                        child.position.x = offset;
                    } else {
                        child.position.y = offset;
                    }
                    offset += if is_row { child.dimensions.width } else { child.dimensions.height } + gap;
                }
                return;
            }
        },
        JustifyContent::SpaceAround => {
            let gap = space / layout_box.children.len() as f32;
            offset = gap / 2.0;
        },
    }

    for child in &mut layout_box.children {
        if is_row {
            child.position.x = offset;
            child.position.y = match layout_box.style.align_items {
                AlignItems::FlexStart => 0.0,
                AlignItems::FlexEnd => cross_axis - child.dimensions.height,
                AlignItems::Center => (cross_axis - child.dimensions.height) / 2.0,
                AlignItems::Stretch => { child.dimensions.height = cross_axis; 0.0 },
            };
        } else {
            child.position.y = offset;
            child.position.x = match layout_box.style.align_items {
                AlignItems::FlexStart => 0.0,
                AlignItems::FlexEnd => cross_axis - child.dimensions.width,
                AlignItems::Center => (cross_axis - child.dimensions.width) / 2.0,
                AlignItems::Stretch => { child.dimensions.width = cross_axis; 0.0 },
            };
        }
        offset += if is_row { child.dimensions.width } else { child.dimensions.height };
    }
}

/// Basic grid layout.
fn layout_grid(layout_box: &mut LayoutBox) {
    // Simple: assume single row, distribute columns
    let columns = layout_box.style.grid_template_columns.len().max(1);
    let col_width = layout_box.dimensions.width / columns as f32;
    for (i, child) in layout_box.children.iter_mut().enumerate() {
        let col = i % columns;
        child.position.x = col as f32 * col_width;
        child.position.y = (i / columns) as f32 * 50.0; // Assume row height
        child.dimensions.width = col_width;
        compute_box_layout(child, col_width, 50.0);
    }
    layout_box.dimensions.height = ((layout_box.children.len() + columns - 1) / columns) as f32 * 50.0;
}

/// Inline layout (simplified as block).
fn layout_inline(layout_box: &mut LayoutBox) {
    layout_block(layout_box);
}

/// Applies positioning.
fn apply_positioning(layout_box: &mut LayoutBox) {
    match layout_box.style.position {
        PositionType::Relative => {
            // Already positioned relatively to parent
        },
        PositionType::Absolute => {
            // Position absolutely (simplified: top-left)
            layout_box.position.x = 0.0;
            layout_box.position.y = 0.0;
        },
        PositionType::Static => {},
    }
}

/// Applies overflow handling.
fn apply_overflow(layout_box: &mut LayoutBox) {
    match layout_box.style.overflow {
        Overflow::Hidden => {
            // Clip children
            for child in &mut layout_box.children {
                if child.position.x + child.dimensions.width > layout_box.dimensions.width {
                    child.dimensions.width = layout_box.dimensions.width - child.position.x;
                }
                if child.position.y + child.dimensions.height > layout_box.dimensions.height {
                    child.dimensions.height = layout_box.dimensions.height - child.position.y;
                }
            }
        },
        _ => {}, // Others not implemented
    }
}

/// Generates display list from layout boxes.
fn generate_display_list(boxes: &[LayoutBox]) -> Vec<RenderCommand> {
    let mut commands = Vec::new();
    for layout_box in boxes {
        // Simple: draw rect for each box
        commands.push(RenderCommand::DrawRect {
            x: layout_box.position.x,
            y: layout_box.position.y,
            width: layout_box.dimensions.width,
            height: layout_box.dimensions.height,
            color: [1.0, 1.0, 1.0, 1.0], // White
        });
        // Recurse for children
        commands.extend(generate_display_list(&layout_box.children));
    }
    commands
}