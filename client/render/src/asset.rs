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

pub type RenderAssetKey = Box<str>;

pub trait RenderAssetTag: RegistryTag<Key = RenderAssetKey>
where RenderAssets: HasRegistry<Self>
{
    const KIND: RenderAssetKind;
}

macro_rules! define_render_assets {
    ($($visibility:vis $name:ident<$reg_ty:ty> { asset_ty: $ty:expr })+) => {
        $(
            define_registry!($visibility $name<RenderAssetKey, $reg_ty>);

            impl RenderAssetTag for $name {
                const KIND: RenderAssetKind = $ty;
            }
        )*
    };
}

define_render_assets! {
    pub Shaders<wgpu::ShaderModule> { asset_ty: RenderAssetKind::Shader }
    pub BindGroupLayouts<wgpu::BindGroupLayout> { asset_ty: RenderAssetKind::BindGroupLayout }
    pub PipelineLayouts<wgpu::PipelineLayout> { asset_ty: RenderAssetKind::PipelineLayout }
    pub RenderPipelines<wgpu::RenderPipeline> { asset_ty: RenderAssetKind::RenderPipeline }
    pub ComputePipelines<wgpu::ComputePipeline> { asset_ty: RenderAssetKind::ComputePipeline }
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
    pub fn get_handle<T: RenderAssetTag>(&self, key: &str) -> Option<Handle<T>>
    where Self: HasRegistry<T> {
        self.get_registry().get_handle(key)
    }

    #[inline]
    pub fn get_or_missing_dep<T: RenderAssetTag>(
        &self,
        key: &str
    ) -> RenderAssetResult<&T::Value>
    where
        Self: HasRegistry<T>
    {
        let handle = self
            .get_handle(key)
            .ok_or(RenderAssetError::missing_dependency::<T>(key.into()))?;
        Ok(&self[handle])
    }
}

impl<T: RenderAssetTag> Index<Handle<T>> for RenderAssets
where Self: HasRegistry<T>
{
    type Output = T::Value;

    #[inline]
    fn index(&self, handle: Handle<T>) -> &Self::Output { &self.get_registry()[handle] }
}


#[derive(Clone, Copy, Display, Debug)]
pub enum RenderAssetKind {
    Shader,
    BindGroupLayout,
    PipelineLayout,
    RenderPipeline,
    ComputePipeline
}

#[derive(Error, Debug)]
pub enum RenderAssetError {
    #[error("Missing {kind} dependency {key}")]
    MissingDependency {
        kind: RenderAssetKind,
        key: RenderAssetKey
    }
}

impl RenderAssetError {
    pub fn missing_dependency<T: RenderAssetTag>(key: RenderAssetKey) -> Self
    where RenderAssets: HasRegistry<T> {
        Self::MissingDependency { kind: T::KIND, key }
    }
}

pub type RenderAssetResult<T> = Result<T, RenderAssetError>;


pub struct RenderAssetLoader<'assets> {
    pub(crate) device: &'assets Device,
    pub(crate) assets: &'assets mut RenderAssets
}

impl<'a> RenderAssetLoader<'a> {
    pub fn create<D: def::RenderAssetDef>(
        &mut self,
        key: impl Into<RenderAssetKey>,
        definition: &D
    ) -> def::HandleResultOf<D>
    where
        RenderAssets: HasRegistry<D::Tag>
    {
        let key = key.into();
        let asset = definition.build(&key, self.device, self.assets)?;
        Ok(self.assets.get_registry_mut().set(key, asset))
    }
}
