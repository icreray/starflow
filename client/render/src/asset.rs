pub mod def;

use std::ops::Index;

use derive_more::Display;
use thiserror::Error;

use starflow_utils::{
    collections::{Handle, HasRegistry, Registry, RegistryTag},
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
    const KIND: Kind;
}

macro_rules! define_render_assets {
    ($($visibility:vis $name:ident<$reg_ty:ty> { asset_ty: $ty:expr })+) => {
        $(
            define_registry!($visibility $name<Key, $reg_ty>);

            impl Tag for $name {
                const KIND: Kind = $ty;
            }
        )*
    };
}

define_render_assets! {
    pub Shaders<wgpu::ShaderModule> { asset_ty: Kind::Shader }
    pub BindGroupLayouts<wgpu::BindGroupLayout> { asset_ty: Kind::BindGroupLayout }
    pub PipelineLayouts<wgpu::PipelineLayout> { asset_ty: Kind::PipelineLayout }
    pub RenderPipelines<wgpu::RenderPipeline> { asset_ty: Kind::RenderPipeline }
    pub ComputePipelines<wgpu::ComputePipeline> { asset_ty: Kind::ComputePipeline }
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
    pub fn get_handle<T: Tag>(&self, key: &str) -> Option<Handle<T>>
    where Self: HasRegistry<T> {
        self.get_registry().get_handle(key)
    }

    #[inline]
    pub fn get_or_missing_dep<T: Tag>(&self, key: &str) -> Result<&T::Value>
    where Self: HasRegistry<T> {
        let handle = self
            .get_handle(key)
            .ok_or_else(|| Error::missing_dependency::<T>(key.into()))?;
        Ok(&self[handle])
    }
}

impl<T: Tag> Index<Handle<T>> for RenderAssets
where Self: HasRegistry<T>
{
    type Output = T::Value;

    #[inline]
    fn index(&self, handle: Handle<T>) -> &Self::Output { &self.get_registry()[handle] }
}


#[derive(Clone, Copy, Display, Debug)]
pub enum Kind {
    Shader,
    BindGroupLayout,
    PipelineLayout,
    RenderPipeline,
    ComputePipeline
}

#[derive(Error, Debug)]
pub enum Error {
    #[error("Missing {kind} dependency {key}")]
    MissingDependency { kind: Kind, key: Key }
}

impl Error {
    pub fn missing_dependency<T: Tag>(key: Key) -> Self
    where RenderAssets: HasRegistry<T> {
        Self::MissingDependency { kind: T::KIND, key }
    }
}

pub type Result<T> = core::result::Result<T, Error>;


pub struct CreationContext<'a> {
    pub(crate) device: &'a Device,
    pub(crate) assets: &'a mut RenderAssets,
    pub(crate) surface_format: wgpu::TextureFormat
}


pub struct Loader<'a> {
    context: CreationContext<'a>
}

impl<'a> Loader<'a> {
    pub(crate) fn new(context: CreationContext<'a>) -> Self { Self { context } }

    pub fn load<D: def::Definition>(
        &mut self,
        key: impl Into<Key>,
        definition: &D
    ) -> def::HandleResultOf<D>
    where
        RenderAssets: HasRegistry<D::Tag>
    {
        let key = key.into();
        let asset = definition.build(&key, &mut self.context)?;
        Ok(self.context.assets.get_registry_mut().set(key, asset))
    }
}
