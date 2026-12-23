use std::iter;

use wgpu::{
    Color, CommandEncoderDescriptor, LoadOp, Operations, RenderPassColorAttachment,
    RenderPassDescriptor, StoreOp
};

use starflow_utils::default;

use crate::{
    RendererCreateError, RendererSettings, SurfaceError,
    asset::{self, RenderAssets, def},
    context::GpuContext,
    surface::{FrameStatus, Surface, SurfaceTarget}
};


pub struct Renderer {
    ctx: GpuContext,
    surface: Surface,
    assets: RenderAssets
}

impl Renderer {
    pub async fn try_new(
        settings: RendererSettings,
        target: impl Into<SurfaceTarget>
    ) -> Result<Self, RendererCreateError> {
        let (context, surface) =
            GpuContext::try_new_with_surface(settings, target).await?;

        Ok(Self {
            ctx: context,
            surface,
            assets: default()
        })
    }

    pub fn asset_loader(&mut self) -> asset::Loader<'_, def::Shader> {
        asset::Loader::new(asset::CreationContext {
            device: &self.ctx.device,
            assets: &mut self.assets,
            surface_format: self.surface.format()
        })
    }

    pub fn render(&self) -> Result<(), SurfaceError> {
        let frame = match self.surface.acquire_next_frame(&self.ctx.device)? {
            FrameStatus::Ready(frame) => frame,
            FrameStatus::Skipped => return Ok(())
        };

        let mut encoder = self
            .ctx
            .device
            .create_command_encoder(&CommandEncoderDescriptor { label: None });

        {
            let _ = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("blit_render_pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &frame.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store
                    }
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None
            });
        }

        self.ctx.queue.submit(iter::once(encoder.finish()));
        self.ctx.queue.present(frame.surface);
        Ok(())
    }
}
