use std::iter;

use wgpu::CommandEncoderDescriptor;

use starflow_utils::{collections::HasRegistry, default};

use crate::{
    RendererCreateError, RendererSettings, SurfaceError,
    asset::{self, RenderAssets},
    bind_group::{BindGroupInit, BindGroups},
    context::GpuContext,
    graph::{RenderGraph, RenderGraphContext, RenderGraphInit},
    resources::{self, RenderResources, RenderResourcesInit},
    surface::{FrameStatus, Surface, SurfaceTarget}
};


pub struct Renderer {
    ctx: GpuContext,
    surface: Surface,
    assets: RenderAssets,
    resources: RenderResources,
    bind_groups: BindGroups,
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
            resources: default(),
            bind_groups: default(),
            graph: default()
        })
    }

    #[must_use]
    pub fn asset_loader(&mut self) -> asset::Loader<'_> {
        asset::Loader::new(asset::CreationContext {
            device: &self.ctx.device,
            assets: &mut self.assets,
            surface_format: self.surface.format()
        })
    }

    #[must_use]
    pub fn init_resources(&mut self) -> RenderResourcesInit<'_> {
        RenderResourcesInit {
            device: &self.ctx.device,
            resources: &mut self.resources,
            surface: &self.surface
        }
    }

    #[must_use]
    pub fn init_bind_groups(&mut self) -> BindGroupInit<'_> {
        BindGroupInit {
            resources: &self.resources,
            device: &self.ctx.device,
            bind_groups: &mut self.bind_groups,
            layouts: self.assets.get_registry()
        }
    }

    #[must_use]
    pub fn init_graph(&mut self) -> RenderGraphInit<'_> {
        RenderGraphInit {
            graph: &mut self.graph,
            assets: &self.assets,
            bind_groups: &self.bind_groups
        }
    }

    #[must_use]
    pub fn prepare(&mut self) -> resources::PrepareContext<'_> {
        resources::PrepareContext {
            resources: &mut self.resources,
            bind_groups: &mut self.bind_groups,
            bind_group_layouts: &self.assets.get_registry(),
            surface: &mut self.surface,
            device: &self.ctx.device,
            queue: &self.ctx.queue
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
            assets: &self.assets,
            bind_groups: &self.bind_groups
        });

        self.ctx.queue.submit(iter::once(encoder.finish()));
        self.ctx.queue.present(frame.surface);
        Ok(())
    }
}
