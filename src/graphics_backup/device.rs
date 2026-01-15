use std::sync::Arc;
use crate::graphics::{GraphicsResult, GraphicsError, types::*};

pub trait GraphicsDevice: Send + Sync {
    fn create_buffer(&self, size: u64) -> GraphicsResult<Buffer>;
    fn create_texture(&self, desc: &TextureDescriptor) -> GraphicsResult<Texture>;
    fn create_pipeline(&self, name: &str) -> GraphicsResult<Pipeline>;
    fn submit_command(&self, command: Command) -> GraphicsResult<()>;
    fn wait_for_idle(&self) -> GraphicsResult<()>;
}

pub struct SoftwareDevice {
    buffers: HashMap<u64, Buffer>,
    textures: HashMap<u64, Texture>,
    next_id: u64,
}

impl SoftwareDevice {
    pub fn new() -> Self {
        Self {
            buffers: HashMap::new(),
            textures: HashMap::new(),
            next_id: 1,
        }
    }
}

impl GraphicsDevice for SoftwareDevice {
    fn create_buffer(&self, size: u64) -> GraphicsResult<Buffer> {
        Ok(Buffer {
            size,
            data: vec![0; size as usize],
        })
    }
    
    fn create_texture(&self, desc: &TextureDescriptor) -> GraphicsResult<Texture> {
        let size = (desc.width * desc.height * 4) as usize; // RGBA
        Ok(Texture {
            width: desc.width,
            height: desc.height,
            data: vec![0; size],
        })
    }
    
    fn create_pipeline(&self, name: &str) -> GraphicsResult<Pipeline> {
        Ok(Pipeline {
            name: name.to_string(),
        })
    }
    
    fn submit_command(&self, _command: Command) -> GraphicsResult<()> {
        // Simple software command processing
        Ok(())
    }
    
    fn wait_for_idle(&self) -> GraphicsResult<()> {
        // Software device is always idle
        Ok(())
    }
}