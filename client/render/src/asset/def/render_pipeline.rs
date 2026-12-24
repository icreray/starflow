pub use wgpu::{
    BlendState, BufferAddress, ColorWrites, DepthStencilState, MultisampleState,
    PrimitiveState, VertexAttribute, VertexStepMode
};

use std::num::NonZeroU32;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use wgpu::RenderPipelineDescriptor;

use starflow_utils::{default, iter::OptionIterExt};

use crate::asset::{
    self, CreationContext, PipelineLayouts, RenderPipelines, Shaders,
    def::{Definition, ResultOf}
};


#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RenderPipeline {
    #[serde(default)]
    pub layout: Option<String>,
    pub vertex: VertexState,
    #[serde(default)]
    pub primitive: PrimitiveState,
    #[serde(default)]
    pub depth_stencil: Option<DepthStencilState>,
    #[serde(default)]
    pub multisample: MultisampleState,
    #[serde(default)]
    pub fragment: Option<FragmentState>,
    #[serde(default)]
    pub multiview_mask: Option<NonZeroU32>
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct VertexState {
    pub module: String,
    #[serde(default)]
    pub buffers: Vec<Option<VertexBufferLayout>>
}

// TODO: Add custom serialization/deserialization for vertex attributes
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct VertexBufferLayout {
    pub array_stride: BufferAddress,
    #[serde(default)]
    pub step_mode: VertexStepMode,
    pub attributes: Vec<VertexAttribute>
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FragmentState {
    pub module: String,
    pub targets: Vec<Option<ColorTargetState>>
}


/// Mirrors [`wgpu::ColorTargetState`]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ColorTargetState {
    format: TextureFormat,
    #[serde(default)]
    blend: Option<BlendState>,
    #[serde(default)]
    write_mask: ColorWrites
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum TextureFormat {
    Named(wgpu::TextureFormat),
    FromSurface
}

impl Definition for RenderPipeline {
    type Tag = RenderPipelines;

    fn build(&self, key: &str, ctx: &mut CreationContext<'_>) -> ResultOf<Self> {
        let layout = self
            .layout
            .as_ref()
            .map(|key| ctx.assets.get_or_missing_dep::<PipelineLayouts>(key))
            .transpose()?;


        let buffers: Box<_> = self
            .vertex
            .buffers
            .iter()
            .map_some(|layout| wgpu::VertexBufferLayout {
                array_stride: layout.array_stride,
                step_mode: layout.step_mode,
                attributes: &layout.attributes
            })
            .collect();

        let vertex = wgpu::VertexState {
            module: ctx
                .assets
                .get_or_missing_dep::<Shaders>(&self.vertex.module)?,
            entry_point: None,
            compilation_options: default(),
            buffers: &buffers
        };

        let mut targets = default();
        let fragment = self
            .fragment
            .as_ref()
            .map(|fragment| -> asset::Result<wgpu::FragmentState<'_>> {
                targets = fragment
                    .targets
                    .iter()
                    .map_some(|target| {
                        let format = match target.format {
                            TextureFormat::Named(f) => f,
                            TextureFormat::FromSurface => ctx.surface_format
                        };
                        wgpu::ColorTargetState {
                            format,
                            blend: target.blend,
                            write_mask: target.write_mask
                        }
                    })
                    .collect::<Box<_>>();
                Ok(wgpu::FragmentState {
                    module: ctx.assets.get_or_missing_dep::<Shaders>(&fragment.module)?,
                    entry_point: None,
                    compilation_options: default(),
                    targets: &targets
                })
            })
            .transpose()?;


        Ok(ctx
            .device
            .create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(key),
                layout,
                vertex,
                primitive: self.primitive,
                depth_stencil: self.depth_stencil.clone(),
                multisample: self.multisample,
                fragment,
                multiview_mask: self.multiview_mask,
                cache: None
            }))
    }
}
