pub mod def;

mod loader;

pub use self::loader::*;

use std::ops::Index;

use thiserror::Error;

use starflow_utils::{
    collections::{Handle, HasRegistry, Registry, RegistryError, RegistryTag},
    define_registry, mark_as_multiregistry
};
use wgpu::Device;


#[derive(Default, Debug)]
pub struct RenderAssets {
    shaders: Registry<Shaders>,
    bind_group_layouts: Registry<BindGroupLayouts>,
    pipeline_layouts: Registry<PipelineLayouts>,
    render_pipelines: Registry<RenderPipelines>,
    compute_pipelines: Registry<ComputePipelines>
}

pub type Key = Box<str>;

pub trait Tag: RegistryTag<Key = Key>
where RenderAssets: HasRegistry<Self>
{
}

macro_rules! define_render_assets {
    ($($visibility:vis $name:ident<$reg_ty:ty>;)+) => {
        $(
            define_registry!($visibility $name<Key, $reg_ty>);
            impl Tag for $name {}
        )*
    };
}

define_render_assets! {
    pub Shaders<wgpu::ShaderModule>;
    pub BindGroupLayouts<wgpu::BindGroupLayout>;
    pub PipelineLayouts<wgpu::PipelineLayout>;
    pub RenderPipelines<wgpu::RenderPipeline>;
    pub ComputePipelines<wgpu::ComputePipeline>;
}

mark_as_multiregistry!(RenderAssets {
    Shaders => self.shaders,
    BindGroupLayouts => self.bind_group_layouts,
    PipelineLayouts => self.pipeline_layouts,
    RenderPipelines => self.render_pipelines,
    ComputePipelines => self.compute_pipelines
});

impl RenderAssets {
    #[inline]
    pub fn handle<T: Tag>(&self, key: &str) -> Option<Handle<T>>
    where Self: HasRegistry<T> {
        self.get_registry().handle(key)
    }

    #[inline]
    pub fn get_or_err<T: Tag>(&self, key: &str) -> Result<&T::Value>
    where Self: HasRegistry<T> {
        Ok(self.get_registry().get_or_err(key)?)
    }
}

impl<T: Tag> Index<Handle<T>> for RenderAssets
where Self: HasRegistry<T>
{
    type Output = T::Value;

    #[inline]
    fn index(&self, handle: Handle<T>) -> &Self::Output { &self.get_registry()[handle] }
}


#[derive(Error, Debug)]
pub enum Error {
    #[error(transparent)]
    MissingDependency(#[from] RegistryError<Key>),
    #[error("Failed to compile shader: {0}")]
    CompileShader(#[from] wesl::Error)
}

pub type Result<T> = core::result::Result<T, Error>;


pub struct CreationContext<'a> {
    pub(crate) device: &'a Device,
    pub(crate) assets: &'a mut RenderAssets,
    pub(crate) surface_format: wgpu::TextureFormat
}
