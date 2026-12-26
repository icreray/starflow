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
    asset::{
        self as rasset, BindGroupLayouts, ComputePipelines, RenderAssets, RenderPipelines
    },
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

use crate::{ClientAppError, render::asset::load_render_assets, voxel};


pub fn initialize_renderer(
    window: &Window
) -> Result<(Renderer, RendererHandles), ClientAppError> {
    let mut renderer =
        future::block_on(Renderer::try_new(default(), window.deref().clone()))?;
    load_render_assets(renderer.asset_loader())?;
    let resources = initialize_resources(renderer.init_resources());
    let bind_groups = initialize_bind_groups(renderer.init_bind_groups(), &resources)?;
    initialize_graph(renderer.init_graph()).map_err(AssetLoadError::from)?;
    Ok((renderer, RendererHandles {
        resources,
        bind_groups
    }))
}

pub struct RendererHandles {
    resources: ResourceHandles,
    bind_groups: BindGroupHandles
}

pub struct ResourceHandles {
    camera: Handle<Buffers>,
    frame: Handle<Textures>,
    frame_sampler: Handle<Samplers>,
    brick_map: Handle<Buffers>,
    brick_pool: Handle<Buffers>,
    clip_params: Handle<Buffers>
}

pub struct BindGroupHandles {
    frame_input_layout: Handle<BindGroupLayouts>,
    frame_output_layout: Handle<BindGroupLayouts>,
    camera: Handle<BindGroups>,
    frame_input: Handle<BindGroups>,
    frame_output: Handle<BindGroups>,
    voxel_world: Handle<BindGroups>
}

fn initialize_resources(mut resources: RenderResourcesInit<'_>) -> ResourceHandles {
    ResourceHandles {
        camera: resources.create_buffer("camera", &BufferDescriptor {
            size: 144,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false
        }),
        frame: resources.create_texture("frame", &TextureDescriptor {
            size: resources.surface.size().into(),
            mip_level_count: 1,
            sample_count: 1,
            format: TextureFormat::Rgba16Float,
            usage: TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING
        }),
        frame_sampler: resources.create_sampler("frame_sampler", &SamplerDescriptor {
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            mag_filter: FilterMode::Nearest,
            min_filter: FilterMode::Nearest,
            ..default()
        }),
        brick_map: resources.create_buffer("brick_map", &BufferDescriptor {
            size: (voxel::PAGE_ENTRIES * size_of::<u32>()) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false
        }),
        brick_pool: resources.create_buffer("brick_pool", &BufferDescriptor {
            size: (voxel::MAX_BRICKS * voxel::VOXELS_PER_BRICK * size_of::<u32>()) as u64,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            mapped_at_creation: false
        }),
        clip_params: resources.create_buffer("clip_params", &BufferDescriptor {
            size: 16,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false
        })
    }
}


fn initialize_bind_groups(
    mut bind_groups: BindGroupInit<'_>,
    res: &ResourceHandles
) -> Result<BindGroupHandles, BindGroupError> {
    let camera_layout = bind_groups.layout_or_err("camera")?;
    let frame_output_layout = bind_groups.layout_or_err("frame_output")?;
    let frame_input_layout = bind_groups.layout_or_err("frame_input")?;
    let voxel_world_layout = bind_groups.layout_or_err("voxel_world")?;

    Ok(BindGroupHandles {
        frame_input_layout,
        frame_output_layout,
        camera: bind_groups
            .create("camera", camera_layout, &[Binding(0).buffer(res.camera)]),
        frame_output: bind_groups.create("frame_output", frame_output_layout, &[
            Binding(0).texture_view(res.frame)
        ]),
        frame_input: bind_groups.create("frame_input", frame_input_layout, &[
            Binding(0).texture_view(res.frame),
            Binding(1).sampler(res.frame_sampler)
        ]),
        voxel_world: bind_groups.create("voxel_world", voxel_world_layout, &[
            Binding(0).buffer(res.brick_map),
            Binding(1).buffer(res.brick_pool),
            Binding(2).buffer(res.clip_params)
        ])
    })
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
    frame_output: Handle<BindGroups>,
    voxel_world: Handle<BindGroups>
}

impl RenderNodeInit for DdaNode {
    fn try_new(assets: &RenderAssets, bind_groups: &BindGroups) -> rasset::Result<Self> {
        Ok(Self {
            dda: assets.handle_or_err("dda")?,
            camera: bind_groups.handle_or_err("camera")?,
            frame_output: bind_groups.handle_or_err("frame_output")?,
            voxel_world: bind_groups.handle_or_err("voxel_world")?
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
        pass.set_bind_group(2, &ctx.bind_groups[self.voxel_world], &[]);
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
