use std::iter;

use wgpu::{
    Color, CommandEncoderDescriptor, LoadOp, Operations, RenderPassColorAttachment,
    RenderPassDescriptor, StoreOp
};

use crate::{RendererCreateError, RendererSettings, context::GpuContext, surface::*};


pub struct Renderer {
    context: GpuContext,
    surface: Surface
}

impl Renderer {
    pub async fn try_new(
        settings: RendererSettings,
        target: impl Into<SurfaceTarget>
    ) -> Result<Self, RendererCreateError> {
        let (context, surface) =
            GpuContext::try_new_with_surface(settings, target).await?;

        Ok(Self { context, surface })
    }

    pub fn render(&self) -> Result<(), SurfaceError> {
        let frame = match self.surface.acquire_next_frame(&self.context.device)? {
            FrameStatus::Ready(frame) => frame,
            FrameStatus::Skipped => return Ok(())
        };

        let mut encoder = self
            .context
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

        self.context.queue.submit(iter::once(encoder.finish()));
        self.context.queue.present(frame.surface);
        Ok(())
    }
}
