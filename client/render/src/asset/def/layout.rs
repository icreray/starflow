pub use wgpu::BindGroupLayoutEntry;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use wgpu::{BindGroupLayoutDescriptor, PipelineLayoutDescriptor};

use starflow_utils::iter::OptionIterExt;

use crate::asset::{
    BindGroupLayouts, CreationContext, PipelineLayouts,
    def::{Definition, ResultOf}
};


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
