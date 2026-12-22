#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use wgpu::ComputePipelineDescriptor;

use starflow_utils::default;

use crate::asset::{
    ComputePipelines, CreationContext, PipelineLayouts, Shaders,
    def::{Definition, ResultOf}
};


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
