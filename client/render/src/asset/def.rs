mod compute_pipeline;
mod layout;
mod render_pipeline;
mod shader;

pub use wgpu::{
    BindGroupLayoutEntry, DepthStencilState, MultisampleState, PrimitiveState,
    VertexAttribute, VertexFormat, VertexStepMode
};

pub use self::{compute_pipeline::*, layout::*, render_pipeline::*, shader::*};

use starflow_utils::collections::{Handle, HasRegistry, RegistryTag};

use crate::asset::{self, CreationContext, RenderAssets};


// TODO: Add custom serde implementations rather than depending on wgpu implementations
pub trait Definition
where RenderAssets: HasRegistry<Self::Tag>
{
    type Tag: asset::Tag;

    fn build(&self, key: &str, ctx: &mut CreationContext<'_>) -> ResultOf<Self>;
}

pub type ValueOf<D> = <<D as Definition>::Tag as RegistryTag>::Value;
pub type HandleOf<D> = Handle<<D as Definition>::Tag>;
pub type ResultOf<D> = super::Result<ValueOf<D>>;
pub type HandleResultOf<D> = super::Result<HandleOf<D>>;
