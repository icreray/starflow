use std::iter;

use wgpu::CommandEncoderDescriptor;

use starflow_utils::default;

use crate::{
    RendererCreateError, RendererSettings, SurfaceError,
    asset::{self, RenderAssets},
    context::GpuContext,
    graph::{RenderGraph, RenderGraphContext, RenderGraphInit},
    surface::{FrameStatus, Surface, SurfaceTarget}
};


pub struct Renderer {
    ctx: GpuContext,
    surface: Surface,
    assets: RenderAssets,
    graph: RenderGraph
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
            assets: default(),
            graph: default()
        })
    }

    pub fn asset_loader(&mut self) -> asset::Loader<'_> {
        asset::Loader::new(asset::CreationContext {
            device: &self.ctx.device,
            assets: &mut self.assets,
            surface_format: self.surface.format()
        })
    }

    pub fn init_graph(&mut self) -> RenderGraphInit<'_> {
        RenderGraphInit {
            assets: &self.assets,
            graph: &mut self.graph
        }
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

        self.graph.execute(RenderGraphContext {
            encoder: &mut encoder,
            frame: &frame,
            assets: &self.assets
        });

        self.ctx.queue.submit(iter::once(encoder.finish()));
        self.ctx.queue.present(frame.surface);
        Ok(())
    }
}
