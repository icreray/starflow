// TODO: Proper public interface for render nodes
pub mod encoder {
    pub use wgpu::{
        Color, ComputePassDescriptor, LoadOp, Operations, RenderPassColorAttachment,
        RenderPassDescriptor, StoreOp
    };
}

use std::ptr::NonNull;

use bumpalo::Bump;

use crate::{
    asset::{self, RenderAssets},
    bind_group::BindGroups,
    surface::RenderFrame
};


pub struct RenderGraphInit<'a> {
    pub(crate) graph: &'a mut RenderGraph,
    pub(crate) assets: &'a RenderAssets,
    pub(crate) bind_groups: &'a BindGroups
}

impl<'a> RenderGraphInit<'a> {
    pub fn push_node<N: RenderNode + Copy + 'static>(&mut self) -> asset::Result<()>
    where N: RenderNodeInit {
        let allocated: &mut dyn RenderNode = self
            .graph
            .arena
            .alloc(N::try_new(self.assets, self.bind_groups)?);
        self.graph.nodes.push(allocated.into());
        Ok(())
    }
}


#[derive(Default)]
pub(crate) struct RenderGraph {
    arena: Bump,
    nodes: Vec<NonNull<dyn RenderNode>>
}

impl RenderGraph {
    #[allow(unsafe_code)]
    pub(crate) fn execute(&self, mut context: RenderGraphContext<'_>) {
        // SAFETY: Nodes are allocated in the arena and live as long as the graph
        for node in self.nodes.iter().map(|ptr| unsafe { ptr.as_ref() }) {
            node.visit(&mut context);
        }
    }
}

pub struct RenderGraphContext<'a> {
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub frame: &'a RenderFrame,
    pub assets: &'a RenderAssets,
    pub bind_groups: &'a BindGroups
}

pub trait RenderNode {
    fn visit(&self, context: &mut RenderGraphContext<'_>);
}

pub trait RenderNodeInit: Sized {
    fn try_new(assets: &RenderAssets, bind_group: &BindGroups) -> asset::Result<Self>;
}
