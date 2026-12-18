use std::num::NonZeroU32;

pub use wgpu::{
    BindGroupLayoutEntry, ColorTargetState, DepthStencilState, MultisampleState,
    PrimitiveState, VertexAttribute, VertexFormat, VertexStepMode
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use wgpu::{
    BindGroupLayoutDescriptor, BufferAddress, ComputePipelineDescriptor, Device,
    PipelineLayoutDescriptor, RenderPipelineDescriptor
};

use starflow_utils::{
    collections::{Handle, HasRegistry, RegistryTag},
    default,
    iter::OptionIterExt
};

use crate::asset::{
    BindGroupLayouts, ComputePipelines, PipelineLayouts, RenderAssetTag, RenderAssets,
    RenderPipelines, Shaders
};


pub trait RenderAssetDef
where RenderAssets: HasRegistry<Self::Tag>
{
    type Tag: RenderAssetTag;

    fn build(&self, key: &str, device: &Device, assets: &RenderAssets) -> ResultOf<Self>;
}

pub type ValueOf<D> = <<D as RenderAssetDef>::Tag as RegistryTag>::Value;
pub type HandleOf<D> = Handle<<D as RenderAssetDef>::Tag>;
pub type ResultOf<D> = super::RenderAssetResult<ValueOf<D>>;
pub type HandleResultOf<D> = super::RenderAssetResult<HandleOf<D>>;


// Shader

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct ShaderDef {
    pub source: String
}

impl ShaderDef {
    pub fn from_source(source: impl Into<String>) -> Self {
        Self {
            source: source.into()
        }
    }
}

impl RenderAssetDef for ShaderDef {
    type Tag = Shaders;

    fn build(
        &self,
        key: &str,
        device: &Device,
        _assets: &RenderAssets
    ) -> ResultOf<Self> {
        Ok(device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(key),
            source: wgpu::ShaderSource::Wgsl(self.source.clone().into())
        }))
    }
}


// BindGroupLayout

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BindGroupLayoutDef {
    pub entries: Vec<BindGroupLayoutEntry>
}

impl RenderAssetDef for BindGroupLayoutDef {
    type Tag = BindGroupLayouts;

    fn build(
        &self,
        key: &str,
        device: &Device,
        _assets: &RenderAssets
    ) -> ResultOf<Self> {
        Ok(device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some(key),
            entries: self.entries.as_slice()
        }))
    }
}


// PipelineLayout

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PipelineLayoutDef {
    pub bind_group_layouts: Vec<Option<String>>,
    #[cfg_attr(feature = "serde", serde(default))]
    pub immediate_size: u32
}

impl RenderAssetDef for PipelineLayoutDef {
    type Tag = PipelineLayouts;

    fn build(&self, key: &str, device: &Device, assets: &RenderAssets) -> ResultOf<Self> {
        let layouts = self
            .bind_group_layouts
            .iter()
            .try_map_some(|key| assets.get_or_missing_dep::<BindGroupLayouts>(key))
            .collect::<Result<Box<_>, _>>()?;

        Ok(device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some(key),
            bind_group_layouts: &layouts,
            immediate_size: self.immediate_size
        }))
    }
}


// RenderPipeline

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RenderPipelineDef {
    pub layout: Option<String>,
    pub vertex: VertexStateDef,
    pub primitive: PrimitiveState,
    pub depth_stencil: Option<DepthStencilState>,
    pub multisample: MultisampleState,
    pub fragment: Option<FragmentStateDef>,
    pub multiview_mask: Option<NonZeroU32>
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct VertexStateDef {
    pub module: String,
    pub buffers: Vec<Option<VertexBufferLayout>>
}

// TODO: Add custom serialization/deserialization for vertex attributes
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct VertexBufferLayout {
    pub array_stride: BufferAddress,
    pub step_mode: VertexStepMode,
    pub attributes: Vec<VertexAttribute>
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FragmentStateDef {
    pub module: String,
    pub targets: Vec<Option<ColorTargetState>>
}

impl RenderAssetDef for RenderPipelineDef {
    type Tag = RenderPipelines;

    fn build(&self, key: &str, device: &Device, assets: &RenderAssets) -> ResultOf<Self> {
        let layout = self
            .layout
            .as_ref()
            .map(|key| assets.get_or_missing_dep::<PipelineLayouts>(&key))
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
            module: assets.get_or_missing_dep::<Shaders>(&self.vertex.module)?,
            entry_point: None,
            compilation_options: default(),
            buffers: &buffers
        };

        let fragment = self
            .fragment
            .as_ref()
            .map(|state| {
                Ok(wgpu::FragmentState {
                    module: assets.get_or_missing_dep::<Shaders>(&state.module)?,
                    entry_point: None,
                    compilation_options: default(),
                    targets: &state.targets
                })
            })
            .transpose()?;


        Ok(device.create_render_pipeline(&RenderPipelineDescriptor {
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
pub struct ComputePipelineDef {
    pub layout: Option<String>,
    pub module: String
}

impl RenderAssetDef for ComputePipelineDef {
    type Tag = ComputePipelines;

    fn build(&self, key: &str, device: &Device, assets: &RenderAssets) -> ResultOf<Self> {
        let layout = self
            .layout
            .as_ref()
            .map(|key| assets.get_or_missing_dep::<PipelineLayouts>(&key))
            .transpose()?;

        Ok(device.create_compute_pipeline(&ComputePipelineDescriptor {
            label: Some(key),
            layout,
            module: assets.get_or_missing_dep::<Shaders>(&self.module)?,
            entry_point: None,
            compilation_options: default(),
            cache: None
        }))
    }
}
