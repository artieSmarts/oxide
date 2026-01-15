use crate::rendering::RenderCommand;
use crate::ui_framework::*;

/// Homepage data structure
#[derive(Clone, PartialEq)]
pub struct HomepageData {
    pub ai_assistant_active: bool,
    pub social_feed_items: Vec<String>,
    pub selected_feed_item: Option<usize>,
}

/// Homepage UI component
pub struct Homepage {
    ai_navigator: AINavigator,
    social_section: SocialSection,
}

impl Homepage {
    pub unsafe fn new() -> Self {
        Homepage {
            ai_navigator: AINavigator::new(),
            social_section: SocialSection::new(),
        }
    }

    pub unsafe fn build(&self, data: &mut HomepageData) -> Vec<RenderCommand> {
        println!(
            "Homepage::build called with data: ai_active={}, feed_items={}",
            data.ai_assistant_active,
            data.social_feed_items.len()
        );

        let mut commands = Vec::new();

        // Create build context
        let mut ctx: BuildCtx<HomepageData> = BuildCtx::new();

        // Layout the homepage UI
        let mut current_y = 0.0;

        // Build AI navigator
        let (nav_w, nav_h) = self
            .ai_navigator
            .build(&mut ctx, data, 0.0, current_y, 1024.0, 80.0);
        current_y += nav_h + 20.0;

        // Build social section
        let (social_w, social_h) = self
            .social_section
            .build(&mut ctx, data, 0.0, current_y, 1024.0, 600.0);

        // Convert UI commands to render commands
        for cmd in ctx.commands {
            match cmd {
                crate::ui_framework::RenderCommand::DrawRect { x, y, w, h, color } => {
                    commands.push(RenderCommand::DrawRect {
                        x,
                        y,
                        width: w,
                        height: h,
                        color: [color.r, color.g, color.b, color.a],
                    });
                }
                crate::ui_framework::RenderCommand::DrawText {
                    text,
                    x,
                    y,
                    size,
                    color,
                } => {
                    commands.push(RenderCommand::DrawText {
                        x,
                        y,
                        text,
                        font_size: size,
                    });
                }
            }
        }

        commands
    }
}

/// AI Assistant Navigator component
pub struct AINavigator;

impl AINavigator {
    pub unsafe fn new() -> Self {
        AINavigator
    }

    pub unsafe fn build(
        &self,
        ctx: &mut BuildCtx<HomepageData>,
        data: &mut HomepageData,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> (f32, f32) {
        println!(
            "AINavigator::build called with ai_active={}",
            data.ai_assistant_active
        );

        let button = Button::new("AI Assistant").on_click(
            |ctx: &mut BuildCtx<HomepageData>, data: &mut HomepageData| {
                data.ai_assistant_active = !data.ai_assistant_active;
                ctx.data_changed = true;
            },
        );

        // Draw background
        ctx.add_command(RenderCommand::DrawRect {
            x,
            y,
            width: w,
            height: h,
            color: [100.0 / 255.0, 149.0 / 255.0, 237.0 / 255.0, 1.0], // Cornflower blue background
        });

        // Build button
        button.build(ctx, data, x + 10.0, y + 10.0, w - 20.0, h - 20.0);

        (w, h)
    }
}

/// Social Media P2P Section
pub struct SocialSection;

impl SocialSection {
    pub unsafe fn new() -> Self {
        SocialSection
    }

    pub unsafe fn build(
        &self,
        ctx: &mut BuildCtx<HomepageData>,
        data: &mut HomepageData,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    ) -> (f32, f32) {
        println!(
            "SocialSection::build called with {} items",
            data.social_feed_items.len()
        );

        // Draw background
        ctx.add_command(RenderCommand::DrawRect {
            x,
            y,
            width: w,
            height: h,
            color: [240.0 / 255.0, 248.0 / 255.0, 255.0 / 255.0, 1.0], // Alice blue background
        });

        // Draw title
        ctx.add_command(RenderCommand::DrawText {
            text: "P2P Social Feed".to_string(),
            x: x + 10.0,
            y: y + 10.0,
            font_size: 18.0,
        });

        let mut current_y = y + 40.0;

        // Add feed items
        for (i, item) in data.social_feed_items.iter().enumerate() {
            let is_selected = data.selected_feed_item == Some(i);
            let background_color = if is_selected {
                Color::rgb8(70, 130, 180) // Steel blue for selected
            } else {
                Color::rgb8(176, 196, 222) // Light steel blue for normal
            };

            let item_y = current_y;
            let item_height = 40.0;

            // Draw item background
            ctx.add_command(RenderCommand::DrawRect {
                x: x + 10.0,
                y: item_y,
                width: w - 20.0,
                height: item_height,
                color: [
                    background_color.r,
                    background_color.g,
                    background_color.b,
                    background_color.a,
                ],
            });

            // Draw item text
            ctx.add_command(RenderCommand::DrawText {
                text: item.clone(),
                x: x + 20.0,
                y: item_y + 5.0,
                font_size: 14.0,
            });

            // Handle clicking
            if ctx.clicked(x + 10.0, item_y, w - 20.0, item_height) {
                data.selected_feed_item = Some(i);
                ctx.data_changed = true;
            }

            current_y += item_height + 5.0;
        }

        (w, h)
    }
}

/// Create default homepage data
pub unsafe fn create_homepage_data() -> HomepageData {
    HomepageData {
        ai_assistant_active: false,
        social_feed_items: vec![
            "User123 posted a new update".to_string(),
            "Community event tomorrow!".to_string(),
            "New P2P connection established".to_string(),
            "Shared media file".to_string(),
            "Group discussion active".to_string(),
        ],
        selected_feed_item: None,
    }
}
