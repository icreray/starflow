mod asset;

pub use self::asset::AssetLoadError;

use std::ops::Deref;

use futures_lite::future;

use starflow_render::{
    Renderer,
    asset::{self as rasset, RenderAssets, RenderPipelines},
    graph::{
        Color, LoadOp, Operations, RenderGraphContext, RenderGraphInit, RenderNode,
        RenderNodeInit, RenderPassColorAttachment, RenderPassDescriptor, StoreOp
    }
};
use starflow_utils::{collections::Handle, default};
use starflow_window::Window;

use crate::{ClientAppError, render::asset::load_render_assets};


pub fn initialize_renderer(window: &Window) -> Result<Renderer, ClientAppError> {
    let mut renderer =
        future::block_on(Renderer::try_new(default(), window.deref().clone()))?;
    load_render_assets(renderer.asset_loader())?;
    initialize_graph(renderer.init_graph()).map_err(AssetLoadError::from)?;
    Ok(renderer)
}

fn initialize_graph(mut graph: RenderGraphInit<'_>) -> rasset::Result<()> {
    graph.push_node::<BlitNode>()?;
    Ok(())
}


struct BlitNode {
    blit: Handle<RenderPipelines>
}

impl RenderNodeInit for BlitNode {
    fn try_new(assets: &RenderAssets) -> rasset::Result<Self> {
        Ok(Self {
            blit: assets.handle_or_err("blit")?
        })
    }
}

impl RenderNode for BlitNode {
    fn visit(&self, ctx: &mut RenderGraphContext<'_>) {
        let mut pass = ctx.encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("blit_render_pass"),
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
        pass.draw(0..3, 0..1);
    }
}
