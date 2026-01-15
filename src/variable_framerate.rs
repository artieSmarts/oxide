//! Variable Framerate System
//! GPU-accelerated frame rate adaptation based on content change detection

use crate::custom_bytemuck::*;

// GPU pixel deviation types
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DeviationParams {
    pub width: u32,
    pub height: u32,
    pub alpha: f32,     // Exponential moving average coefficient
    pub threshold: f32, // Minimum deviation threshold
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RegionEntry {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub max_deviation: f32,
}

unsafe impl Pod for DeviationParams {}
unsafe impl Zeroable for DeviationParams {}

unsafe impl Pod for RegionEntry {}
unsafe impl Zeroable for RegionEntry {}

#[derive(Debug, Clone)]
pub struct Region {
    pub entry: RegionEntry,
}

impl Region {
    pub unsafe fn new(entry: RegionEntry) -> Self {
        Self { entry }
    }
}

/// GPU-accelerated frame buffer storage
pub struct FrameBuffers {
    buffers: [Vec<crate::safe_cast::PixelRGBA>; 3],
    current_index: usize,
}

impl FrameBuffers {
    pub unsafe fn new(width: u32, height: u32) -> Self {
        let buffer_size = (width as usize * height as usize) as usize;
        let buffers = [
            vec![
                crate::safe_cast::PixelRGBA {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 255
                };
                buffer_size
            ],
            vec![
                crate::safe_cast::PixelRGBA {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 255
                };
                buffer_size
            ],
            vec![
                crate::safe_cast::PixelRGBA {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 255
                };
                buffer_size
            ],
        ];

        Self {
            buffers,
            current_index: 0,
        }
    }

    pub unsafe fn current(&self) -> &[crate::safe_cast::PixelRGBA] {
        &self.buffers[self.current_index]
    }

    pub unsafe fn previous(&self) -> &[crate::safe_cast::PixelRGBA] {
        let prev_index = (self.current_index + 2) % 3;
        &self.buffers[prev_index]
    }

    pub unsafe fn write_frame(&mut self, frame_data: &[crate::safe_cast::PixelRGBA]) {
        self.buffers[self.current_index].copy_from_slice(frame_data);
    }

    pub unsafe fn advance(&mut self) {
        self.current_index = (self.current_index + 1) % 3;
    }
}

/// GPU-accelerated pixel deviation tracking system
pub struct PixelDeviationTracker {
    // Frame buffers (triple buffering)
    frame_buffers: FrameBuffers,

    // GPU resources
    device: Box<dyn crate::graphics::device::GraphicsDevice>,
    compute_pipeline: crate::graphics::Pipeline,
    previous_frame_buffer: crate::graphics::Buffer,
    current_frame_buffer: crate::graphics::Buffer,
    deviation_buffer: crate::graphics::Buffer,
    filtered_deviation_buffer: crate::graphics::Buffer,
    params_buffer: crate::graphics::Buffer,

    // Deviation data (CPU-side for region processing)
    deviations: Vec<f32>,
    filtered_deviations: Vec<f32>,

    // Region tracking
    region_map: Vec<RegionEntry>,
    max_regions: usize,

    // Adaptive refresh regions
    adaptive_regions: Vec<Region>,
    // Parameters
    params: DeviationParams,
}

impl PixelDeviationTracker {
    /// Create new GPU-accelerated pixel deviation tracker
    pub unsafe fn new(
        device: Box<dyn crate::graphics::device::GraphicsDevice>,
        width: u32,
        height: u32,
        max_regions: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // Initialize frame buffers
        let frame_buffers = FrameBuffers::new(width, height);

        let buffer_size = (width as usize * height as usize) as usize;

        // Create GPU buffers
        let previous_frame_buffer = device.create_buffer(&crate::graphics::types::BufferDesc {
            size: (buffer_size * std::mem::size_of::<[f32; 4]>()) as u64,
            usage: crate::graphics::types::BufferUsages::STORAGE
                | crate::graphics::types::BufferUsages::COPY_DST,
            mapped_at_creation: false,
            label: Some("previous_frame".to_string()),
        })?;

        let current_frame_buffer = device.create_buffer(&crate::graphics::types::BufferDesc {
            size: (buffer_size * std::mem::size_of::<[f32; 4]>()) as u64,
            usage: crate::graphics::types::BufferUsages::STORAGE
                | crate::graphics::types::BufferUsages::COPY_DST,
            mapped_at_creation: false,
            label: Some("current_frame".to_string()),
        })?;

        let deviation_buffer = device.create_buffer(&crate::graphics::types::BufferDesc {
            size: (buffer_size * std::mem::size_of::<f32>()) as u64,
            usage: crate::graphics::types::BufferUsages::STORAGE
                | crate::graphics::types::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
            label: Some("deviations".to_string()),
        })?;

        let filtered_deviation_buffer =
            device.create_buffer(&crate::graphics::types::BufferDesc {
                size: (buffer_size * std::mem::size_of::<f32>()) as u64,
                usage: crate::graphics::types::BufferUsages::STORAGE
                    | crate::graphics::types::BufferUsages::COPY_DST
                    | crate::graphics::types::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
                label: Some("filtered_deviations".to_string()),
            })?;

        let params_buffer = device.create_buffer(&crate::graphics::types::BufferDesc {
            size: std::mem::size_of::<DeviationParams>() as u64,
            usage: crate::graphics::types::BufferUsages::UNIFORM
                | crate::graphics::types::BufferUsages::COPY_DST,
            mapped_at_creation: false,
            label: Some("deviation_params".to_string()),
        })?;

        // Create compute shader
        let shader_source = include_str!("shaders/deviation_compute.wgsl");
        let shader = device.create_shader(&crate::graphics::types::ShaderDesc {
            source: crate::graphics::types::ShaderSource::Wgsl(shader_source.to_string()),
            label: Some("deviation_compute".to_string()),
        })?;

        // Create compute pipeline
        let compute_pipeline =
            device.create_compute_pipeline(&crate::graphics::types::PipelineDesc {
                vertex: crate::graphics::types::ShaderDesc {
                    source: crate::graphics::types::ShaderSource::Wgsl("".to_string()),
                    label: None,
                },
                fragment: None,
                compute: Some(crate::graphics::types::ShaderDesc {
                    source: crate::graphics::types::ShaderSource::Wgsl(shader_source.to_string()),
                    label: Some("deviation_compute".to_string()),
                }),
                layout: None,
                vertex_layouts: Vec::new(),
                primitive: crate::graphics::types::PrimitiveState::default(),
                depth_stencil: None,
                multisample: crate::graphics::types::MultisampleState::default(),
                label: Some("deviation_pipeline".to_string()),
            })?;

        let deviations = vec![0.0f32; buffer_size];
        let filtered_deviations = vec![0.0f32; buffer_size];

        let params = DeviationParams {
            width,
            height,
            alpha: 0.3,      // Exponential moving average coefficient
            threshold: 0.01, // Minimum deviation threshold
        };

        // Upload initial parameters
        device.write_buffer(&params_buffer, 0, crate::custom_bytemuck::bytes_of(&params));

        let region_map = Vec::with_capacity(max_regions);
        let adaptive_regions = Vec::new();

        Ok(Self {
            frame_buffers,
            device,
            compute_pipeline,
            previous_frame_buffer,
            current_frame_buffer,
            deviation_buffer,
            filtered_deviation_buffer,
            params_buffer,
            deviations,
            filtered_deviations,
            region_map,
            max_regions,
            params,
            adaptive_regions,
        })
    }

    /// Update with new frame data and compute deviations on GPU
    pub unsafe fn update_frame(
        &mut self,
        frame_data: &[crate::safe_cast::PixelRGBA],
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Write to current frame buffer
        self.frame_buffers.write_frame(frame_data);

        // Convert RGBA frames to GPU format (vec4<f32>)
        let current_rgba: Vec<[f32; 4]> = self
            .frame_buffers
            .current()
            .iter()
            .map(|p| {
                [
                    p.r as f32 / 255.0,
                    p.g as f32 / 255.0,
                    p.b as f32 / 255.0,
                    p.a as f32 / 255.0,
                ]
            })
            .collect();

        let previous_rgba: Vec<[f32; 4]> = self
            .frame_buffers
            .previous()
            .iter()
            .map(|p| {
                [
                    p.r as f32 / 255.0,
                    p.g as f32 / 255.0,
                    p.b as f32 / 255.0,
                    p.a as f32 / 255.0,
                ]
            })
            .collect();

        // Upload frame data to GPU
        self.device.write_buffer(
            &self.previous_frame_buffer,
            0,
            crate::custom_bytemuck::cast_slice(&previous_rgba),
        );
        self.device.write_buffer(
            &self.current_frame_buffer,
            0,
            crate::custom_bytemuck::cast_slice(&current_rgba),
        );

        // Execute compute shader
        let command_buffer = self.device.create_command_buffer(
            &crate::graphics::types::CommandEncoderDescriptor {
                label: Some("deviation_compute".to_string()),
            },
        )?;

        {
            let mut compute_pass =
                self.device
                    .begin_compute_pass(&crate::graphics::types::ComputePassDesc {
                        label: Some("deviation_pass".to_string()),
                        timestamp_writes: None,
                    })?;

            compute_pass.set_pipeline(&self.compute_pipeline);

            // Create bind group
            let bind_group =
                self.device
                    .create_bind_group(&crate::graphics::types::BindGroupDescriptor {
                        label: Some("deviation_bind_group".to_string()),
                        layout: self.compute_pipeline.get_bind_group_layout(0)?,
                        entries: vec![
                            crate::graphics::types::BindGroupEntry {
                                binding: 0,
                                resource: crate::graphics::types::BindingResource::Buffer(
                                    crate::graphics::types::BufferBinding {
                                        buffer: self.previous_frame_buffer.clone(),
                                        offset: 0,
                                        size: Some(
                                            std::num::NonZeroU64::new(
                                                (previous_rgba.len()
                                                    * std::mem::size_of::<[f32; 4]>())
                                                    as u64,
                                            )
                                            .unwrap(),
                                        ),
                                    },
                                ),
                            },
                            crate::graphics::types::BindGroupEntry {
                                binding: 1,
                                resource: crate::graphics::types::BindingResource::Buffer(
                                    crate::graphics::types::BufferBinding {
                                        buffer: self.current_frame_buffer.clone(),
                                        offset: 0,
                                        size: Some(
                                            std::num::NonZeroU64::new(
                                                (current_rgba.len()
                                                    * std::mem::size_of::<[f32; 4]>())
                                                    as u64,
                                            )
                                            .unwrap(),
                                        ),
                                    },
                                ),
                            },
                            crate::graphics::types::BindGroupEntry {
                                binding: 2,
                                resource: crate::graphics::types::BindingResource::Buffer(
                                    crate::graphics::types::BufferBinding {
                                        buffer: self.deviation_buffer.clone(),
                                        offset: 0,
                                        size: Some(
                                            std::num::NonZeroU64::new(
                                                (self.deviations.len() * std::mem::size_of::<f32>())
                                                    as u64,
                                            )
                                            .unwrap(),
                                        ),
                                    },
                                ),
                            },
                            crate::graphics::types::BindGroupEntry {
                                binding: 3,
                                resource: crate::graphics::types::BindingResource::Buffer(
                                    crate::graphics::types::BufferBinding {
                                        buffer: self.filtered_deviation_buffer.clone(),
                                        offset: 0,
                                        size: Some(
                                            std::num::NonZeroU64::new(
                                                (self.filtered_deviations.len()
                                                    * std::mem::size_of::<f32>())
                                                    as u64,
                                            )
                                            .unwrap(),
                                        ),
                                    },
                                ),
                            },
                            crate::graphics::types::BindGroupEntry {
                                binding: 4,
                                resource: crate::graphics::types::BindingResource::Buffer(
                                    crate::graphics::types::BufferBinding {
                                        buffer: self.params_buffer.clone(),
                                        offset: 0,
                                        size: Some(
                                            std::num::NonZeroU64::new(std::mem::size_of::<
                                                DeviationParams,
                                            >(
                                            )
                                                as u64)
                                            .unwrap(),
                                        ),
                                    },
                                ),
                            },
                        ],
                    })?;

            compute_pass.set_bind_group(0, &bind_group, &[]);

            // Dispatch compute workgroups (16x16 per workgroup)
            let workgroups_x = (self.params.width + 15) / 16;
            let workgroups_y = (self.params.height + 15) / 16;
            compute_pass.dispatch_workgroups(workgroups_x, workgroups_y, 1);
        }

        // Read back results
        self.device.read_buffer(
            &self.deviation_buffer,
            0,
            crate::custom_bytemuck::cast_slice_mut(&mut self.deviations),
        );
        self.device.read_buffer(
            &self.filtered_deviation_buffer,
            0,
            crate::custom_bytemuck::cast_slice_mut(&mut self.filtered_deviations),
        );

        // Advance frame buffer
        self.frame_buffers.advance();

        Ok(())
    }

    /// Get deviation data
    pub unsafe fn get_deviations(&self) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        Ok(self.filtered_deviations.clone())
    }

    /// Update region map based on deviations (CPU-based region detection)
    pub unsafe fn update_regions(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.region_map.clear();

        // Simple region detection - group pixels above threshold
        let mut visited = vec![false; self.filtered_deviations.len()];

        for y in 0..self.params.height as usize {
            for x in 0..self.params.width as usize {
                let idx = y * self.params.width as usize + x;

                if visited[idx] || self.filtered_deviations[idx] < self.params.threshold {
                    continue;
                }

                // Flood fill to find region
                let mut region_pixels = Vec::new();
                let mut stack = vec![(x, y)];
                let mut max_dev = 0.0f32;

                while let Some((cx, cy)) = stack.pop() {
                    let cidx = cy * self.params.width as usize + cx;

                    if cx >= self.params.width as usize
                        || cy >= self.params.height as usize
                        || visited[cidx]
                        || self.filtered_deviations[cidx] < self.params.threshold
                    {
                        continue;
                    }

                    visited[cidx] = true;
                    region_pixels.push((cx, cy));
                    max_dev = max_dev.max(self.filtered_deviations[cidx]);

                    // Add neighbors
                    if cx > 0 {
                        stack.push((cx - 1, cy));
                    }
                    if cx + 1 < self.params.width as usize {
                        stack.push((cx + 1, cy));
                    }
                    if cy > 0 {
                        stack.push((cx, cy - 1));
                    }
                    if cy + 1 < self.params.height as usize {
                        stack.push((cx, cy + 1));
                    }
                }

                if region_pixels.len() > 10 {
                    // Minimum region size
                    let min_x = region_pixels.iter().map(|(x, _)| *x).min().unwrap();
                    let max_x = region_pixels.iter().map(|(x, _)| *x).max().unwrap();
                    let min_y = region_pixels.iter().map(|(_, y)| *y).min().unwrap();
                    let max_y = region_pixels.iter().map(|(_, y)| *y).max().unwrap();

                    self.region_map.push(RegionEntry {
                        x: min_x as u32,
                        y: min_y as u32,
                        width: (max_x - min_x + 1) as u32,
                        height: (max_y - min_y + 1) as u32,
                        max_deviation: max_dev,
                    });

                    if self.region_map.len() >= self.max_regions {
                        break;
                    }
                }
            }
        }

        Ok(())
    }

    /// Get current region map
    pub unsafe fn get_regions(&self) -> &[RegionEntry] {
        &self.region_map
    }

    /// Get total number of changed pixels
    pub unsafe fn get_changed_pixel_count(&self) -> Result<usize, Box<dyn std::error::Error>> {
        Ok(self
            .filtered_deviations
            .iter()
            .filter(|&&d| d >= self.params.threshold)
            .count())
    }
}
