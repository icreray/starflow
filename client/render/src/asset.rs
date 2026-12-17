use std::ops::Index;

use starflow_utils::{
    collections::{Handle, HasRegistry, Registry, RegistryTag},
    define_registry, mark_as_multiregistry
};


#[derive(Default, Debug)]
pub struct RenderAssets {
    shaders: Registry<Shaders>,
    bind_group_layouts: Registry<BindGroupLayouts>,
    pipeline_layouts: Registry<PipelineLayouts>,
    render_pipelines: Registry<RenderPipelines>,
    compute_pipelines: Registry<ComputePipelines>
}

pub type RenderAssetKey = Box<str>;

define_registry!(pub Shaders<RenderAssetKey, wgpu::ShaderModule>);
define_registry!(pub BindGroupLayouts<RenderAssetKey, wgpu::BindGroupLayout>);
define_registry!(pub PipelineLayouts<RenderAssetKey, wgpu::PipelineLayout>);
define_registry!(pub RenderPipelines<RenderAssetKey, wgpu::RenderPipeline>);
define_registry!(pub ComputePipelines<RenderAssetKey, wgpu::ComputePipeline>);

mark_as_multiregistry!(RenderAssets {
    Shaders => self.shaders,
    BindGroupLayouts => self.bind_group_layouts,
    PipelineLayouts => self.pipeline_layouts,
    RenderPipelines => self.render_pipelines,
    ComputePipelines => self.compute_pipelines
});

impl RenderAssets {
    #[inline]
    pub fn get_handle<T: RegistryTag<Key = RenderAssetKey>>(
        &self,
        key: &str
    ) -> Option<Handle<T>>
    where
        Self: HasRegistry<T>
    {
        self.get_registry().get_handle(key)
    }
}

impl<T: RegistryTag<Key = RenderAssetKey>> Index<Handle<T>> for RenderAssets
where Self: HasRegistry<T>
{
    type Output = T::Value;

    #[inline]
    fn index(&self, handle: Handle<T>) -> &Self::Output { &self.get_registry()[handle] }
}
