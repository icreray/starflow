use std::num::NonZeroU32;

pub use wgpu::{
    BindGroupLayoutEntry, DepthStencilState, MultisampleState, PrimitiveState,
    VertexAttribute, VertexFormat, VertexStepMode
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use wgpu::{
    BindGroupLayoutDescriptor, BlendState, BufferAddress, ColorWrites,
    ComputePipelineDescriptor, PipelineLayoutDescriptor, RenderPipelineDescriptor
};

use starflow_utils::{
    collections::{Handle, HasRegistry, RegistryTag},
    default,
    iter::OptionIterExt
};

use crate::asset::{
    self, BindGroupLayouts, ComputePipelines, CreationContext, PipelineLayouts,
    RenderAssets, RenderPipelines, Shaders
};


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


// Shader

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Shader {
    pub source: String
}

impl Shader {
    pub fn from_source(source: impl Into<String>) -> Self {
        Self {
            source: source.into()
        }
    }
}

impl Definition for Shader {
    type Tag = Shaders;

    fn build(&self, key: &str, ctx: &mut CreationContext<'_>) -> ResultOf<Self> {
        Ok(ctx
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(key),
                source: wgpu::ShaderSource::Wgsl(self.source.as_str().into())
            }))
    }
}


// BindGroupLayout

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BindGroupLayout {
    pub entries: Vec<BindGroupLayoutEntry>
}

impl Definition for BindGroupLayout {
    type Tag = BindGroupLayouts;

    fn build(&self, key: &str, ctx: &mut CreationContext<'_>) -> ResultOf<Self> {
        Ok(ctx
            .device
            .create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some(key),
                entries: self.entries.as_slice()
            }))
    }
}


// PipelineLayout

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PipelineLayout {
    pub bind_group_layouts: Vec<Option<String>>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub immediate_size: u32
}

impl Definition for PipelineLayout {
    type Tag = PipelineLayouts;

    fn build(&self, key: &str, ctx: &mut CreationContext<'_>) -> ResultOf<Self> {
        let layouts = self
            .bind_group_layouts
            .iter()
            .try_map_some(|key| ctx.assets.get_or_missing_dep::<BindGroupLayouts>(key))
            .collect::<Result<Box<_>, _>>()?;

        Ok(ctx
            .device
            .create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some(key),
                bind_group_layouts: &layouts,
                immediate_size: self.immediate_size
            }))
    }
}


// RenderPipeline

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

/// Allows to use concrete [`wgpu::TextureFormat`] or to use surface texture format,
/// whicn cannot be known without creating the surface.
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
            .map(|fragment| {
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


// ComputePipeline

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ComputePipeline {
    #[serde(default)]
    pub layout: Option<String>,
    pub module: String
}

impl Definition for ComputePipeline {
    type Tag = ComputePipelines;

    fn build(&self, key: &str, ctx: &mut CreationContext<'_>) -> ResultOf<Self> {
        let layout = self
            .layout
            .as_ref()
            .map(|key| ctx.assets.get_or_missing_dep::<PipelineLayouts>(key))
            .transpose()?;

        Ok(ctx
            .device
            .create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some(key),
                layout,
                module: ctx.assets.get_or_missing_dep::<Shaders>(&self.module)?,
                entry_point: None,
                compilation_options: default(),
                cache: None
            }))
    }
}
