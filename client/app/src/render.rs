mod asset;
mod state;

pub use self::{
    asset::AssetLoadError,
    state::{IntoExtracted, RenderState}
};

use std::ops::Deref;

use futures_lite::future;

use starflow_render::{
    Renderer,
    asset::{self as rasset, ComputePipelines, RenderAssets, RenderPipelines},
    bind_group::{BindGroupError, BindGroupInit, BindGroups, Binding},
    graph::{
        RenderGraphContext, RenderGraphInit, RenderNode, RenderNodeInit,
        encoder::{
            Color, ComputePassDescriptor, LoadOp, Operations, RenderPassColorAttachment,
            RenderPassDescriptor, StoreOp
        }
    },
    resources::{
        AddressMode, BufferDescriptor, BufferUsages, Buffers, FilterMode,
        RenderResourcesInit, SamplerDescriptor, Samplers, TextureDescriptor,
        TextureFormat, TextureUsages, Textures
    }
};
use starflow_utils::{Size2, collections::Handle, default};
use starflow_window::Window;

use crate::{ClientAppError, render::asset::load_render_assets};


pub fn initialize_renderer(
    window: &Window
) -> Result<(Renderer, ResourceHandles), ClientAppError> {
    let mut renderer =
        future::block_on(Renderer::try_new(default(), window.deref().clone()))?;
    load_render_assets(renderer.asset_loader())?;
    let resources = initialize_resources(renderer.init_resources());
    initialize_bind_groups(renderer.init_bind_groups(), &resources)?;
    initialize_graph(renderer.init_graph()).map_err(AssetLoadError::from)?;
    Ok((renderer, resources))
}

pub struct ResourceHandles {
    camera: Handle<Buffers>,
    frame: Handle<Textures>,
    frame_sampler: Handle<Samplers>
}

fn initialize_resources(mut resources: RenderResourcesInit<'_>) -> ResourceHandles {
    let camera = resources.create_buffer("camera", &BufferDescriptor {
        size: 144,
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false
    });

    let frame = resources.create_texture("frame", &TextureDescriptor {
        size: resources.surface.size().into(),
        mip_level_count: 1,
        sample_count: 1,
        format: TextureFormat::Rgba16Float,
        usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING
    });

    let frame_sampler = resources.create_sampler("frame_sampler", &SamplerDescriptor {
        address_mode_u: AddressMode::ClampToEdge,
        address_mode_v: AddressMode::ClampToEdge,
        mag_filter: FilterMode::Nearest,
        min_filter: FilterMode::Nearest,
        ..default()
    });

    ResourceHandles {
        camera,
        frame,
        frame_sampler
    }
}


fn initialize_bind_groups(
    mut bind_groups: BindGroupInit<'_>,
    res: &ResourceHandles
) -> Result<(), BindGroupError> {
    bind_groups.create("camera", &[
        Binding(0).buffer(&bind_groups.resources[res.camera])
    ])?;
    bind_groups.create("frame_output", &[
        Binding(0).texture_view(&bind_groups.resources[res.frame])
    ])?;
    bind_groups.create("frame_input", &[
        Binding(0).texture_view(&bind_groups.resources[res.frame]),
        Binding(1).sampler(&bind_groups.resources[res.frame_sampler])
    ])?;
    Ok(())
}

// Graph

fn initialize_graph(mut graph: RenderGraphInit<'_>) -> rasset::Result<()> {
    graph.push_node::<DdaNode>()?;
    graph.push_node::<BlitNode>()?;
    Ok(())
}


#[derive(Clone, Copy)]
struct DdaNode {
    dda: Handle<ComputePipelines>,
    camera: Handle<BindGroups>,
    frame_output: Handle<BindGroups>
}

impl RenderNodeInit for DdaNode {
    fn try_new(assets: &RenderAssets, bind_groups: &BindGroups) -> rasset::Result<Self> {
        Ok(Self {
            dda: assets.handle_or_err("dda")?,
            camera: bind_groups.handle_or_err("camera")?,
            frame_output: bind_groups.handle_or_err("frame_output")?
        })
    }
}

impl RenderNode for DdaNode {
    fn visit(&self, ctx: &mut RenderGraphContext<'_>) {
        let Size2 { width, height } = ctx.frame.size();
        let mut pass = ctx.encoder.begin_compute_pass(&ComputePassDescriptor {
            label: Some("dda"),
            timestamp_writes: None
        });
        // TODO: Write pass wrapper to pass handles without calling ctx.assets/ctx.bind_groups
        pass.set_pipeline(&ctx.assets[self.dda]);
        pass.set_bind_group(0, &ctx.bind_groups[self.camera], &[]);
        pass.set_bind_group(1, &ctx.bind_groups[self.frame_output], &[]);
        pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
    }
}


#[derive(Clone, Copy)]
struct BlitNode {
    blit: Handle<RenderPipelines>,
    frame_input: Handle<BindGroups>
}

impl RenderNodeInit for BlitNode {
    fn try_new(assets: &RenderAssets, bind_groups: &BindGroups) -> rasset::Result<Self> {
        Ok(Self {
            blit: assets.handle_or_err("blit")?,
            frame_input: bind_groups.handle_or_err("frame_input")?
        })
    }
}

impl RenderNode for BlitNode {
    fn visit(&self, ctx: &mut RenderGraphContext<'_>) {
        let mut pass = ctx.encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("blit"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &ctx.frame.view,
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
        pass.set_pipeline(&ctx.assets[self.blit]);
        pass.set_bind_group(0, &ctx.bind_groups[self.frame_input], &[]);
        pass.draw(0..3, 0..1);
    }
}
