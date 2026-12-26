pub mod asset;
pub mod bind_group;
pub mod graph;
pub mod resources;

mod context;
mod renderer;
mod surface;

pub use wgpu::{Backends, Features, Limits, MemoryHints};

pub use self::{renderer::Renderer, surface::SurfaceError};

use thiserror::Error;

use starflow_utils::default;


#[derive(Clone, Debug)]
pub struct RendererSettings {
    pub backends: Backends,
    pub required_features: Features,
    pub required_limits: Limits,
    pub memory_hints: MemoryHints
}

impl Default for RendererSettings {
    fn default() -> Self {
        Self {
            backends: Backends::VULKAN,
            required_features: default(),
            required_limits: default(),
            memory_hints: MemoryHints::Performance
        }
    }
}


#[derive(Error, Debug)]
pub enum RendererCreateError {
    #[error("Failed to request adapter")]
    RequestAdapter(#[from] wgpu::RequestAdapterError),
    #[error("Failed to create surface")]
    CreateSurface(#[from] wgpu::CreateSurfaceError),
    #[error("Failed to request device")]
    RequestDevice(#[from] wgpu::RequestDeviceError),
    #[error("Surface is not supported by adapter")]
    SurfaceNotSupported
}
