use std::num::NonZeroU32;

use thiserror::Error;
use wgpu::{
    CurrentSurfaceTexture, Device, Extent3d, SurfaceConfiguration, TextureFormat,
    TextureView
};

use starflow_utils::{Size2, default};

use crate::{RendererCreateError, context::GpuContext};


/// Handle to presentable surface which created from owned source (e.g. from `Arc<Window>`)
pub struct Surface {
    inner: wgpu::Surface<'static>,
    config: SurfaceConfiguration
}

impl Surface {
    pub(crate) fn configured(
        context: &GpuContext,
        surface: wgpu::Surface<'static>,
        size: Size2<u32>
    ) -> Result<Self, RendererCreateError> {
        let config = surface
            .get_default_config(&context.adapter, size.width.max(1), size.height.max(1))
            .ok_or(RendererCreateError::SurfaceNotSupported)?;
        surface.configure(&context.device, &config);
        Ok(Self {
            inner: surface,
            config
        })
    }

    pub fn size(&self) -> Size2<u32> { Size2::new(self.config.width, self.config.height) }
    pub fn format(&self) -> TextureFormat { self.config.format }

    pub(crate) fn _resize(&mut self, device: &Device, size: Size2<NonZeroU32>) {
        self.config.width = size.width.get();
        self.config.height = size.height.get();
        self.inner.configure(device, &self.config);
    }

    pub(crate) fn acquire_next_frame(
        &self,
        device: &Device
    ) -> Result<FrameStatus, SurfaceError> {
        #[allow(clippy::enum_glob_use)]
        use CurrentSurfaceTexture::*;

        let texture = match self.inner.get_current_texture() {
            Success(texture) => texture,
            Suboptimal(_) | Outdated => {
                self.inner.configure(device, &self.config);
                match self.inner.get_current_texture() {
                    Success(texture) | Suboptimal(texture) => texture,
                    Outdated | Occluded | Timeout => return Ok(FrameStatus::Skipped),
                    Lost => return Err(SurfaceError::Lost),
                    Validation => return Err(SurfaceError::Validation)
                }
            }
            Occluded | Timeout => return Ok(FrameStatus::Skipped),
            Lost => return Err(SurfaceError::Lost),
            Validation => return Err(SurfaceError::Validation)
        };

        let view = texture.texture.create_view(&default());

        Ok(FrameStatus::Ready(RenderFrame {
            surface: texture,
            view
        }))
    }
}


#[must_use]
pub(crate) enum FrameStatus {
    Ready(RenderFrame),
    Skipped
}

#[derive(Error, Debug)]
pub enum SurfaceError {
    #[error("Rendering surface was lost and could not be recovered")]
    Lost,
    #[error("Rendering surface validation failed")]
    Validation
}


/// Current frame to draw on
pub struct RenderFrame {
    pub(crate) surface: wgpu::SurfaceTexture,
    pub view: TextureView
}

impl RenderFrame {
    pub fn size(&self) -> Size2<u32> {
        let Extent3d { width, height, .. } = self.surface.texture.size();
        Size2::new(width, height)
    }
}


/// The owned source of a surface (e.g. `Arc<Window>`)
pub struct SurfaceTarget {
    pub(crate) inner: wgpu::SurfaceTarget<'static>,
    pub(crate) size: Size2<u32>
}


#[cfg(feature = "winit")]
pub mod winit {
    use std::sync::Arc;
    use winit::window::Window;

    use super::SurfaceTarget;

    impl From<Arc<Window>> for SurfaceTarget {
        fn from(window: Arc<Window>) -> Self {
            let size = window.inner_size();
            Self {
                inner: window.into(),
                size: size.into()
            }
        }
    }
}
