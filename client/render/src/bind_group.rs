use derive_more::{Deref, DerefMut, Index, IndexMut};
use thiserror::Error;
use wgpu::{BindGroupDescriptor, BufferAddress, BufferBinding, BufferSize, Device};

use starflow_utils::collections::{Handle, Registry, RegistryTag};

use crate::{
    asset::BindGroupLayouts,
    resources::{Buffers, RenderResources, Samplers, Textures}
};


pub struct BindGroupInit<'a> {
    pub resources: &'a RenderResources,
    pub(crate) layouts: &'a Registry<BindGroupLayouts>,
    pub(crate) device: &'a Device,
    pub(crate) bind_groups: &'a mut BindGroups
}

impl<'a> BindGroupInit<'a> {
    pub fn layout_or_err(
        &self,
        key: &str
    ) -> Result<Handle<BindGroupLayouts>, BindGroupError> {
        self.layouts
            .handle(key)
            .ok_or_else(|| BindGroupError::MissingLayout(key.into()))
    }

    pub fn create<'desc>(
        &mut self,
        key: impl Into<Box<str>>,
        layout: Handle<BindGroupLayouts>,
        entries: &'desc [BindingEntry]
    ) -> Handle<BindGroups> {
        let key = key.into();

        let entries: Box<_> = entries.iter().map(|e| e.to_wgpu(self.resources)).collect();

        let bind_group = self.device.create_bind_group(&BindGroupDescriptor {
            label: Some(&key),
            layout: &self.layouts[layout],
            entries: &entries
        });
        self.bind_groups.set(key, bind_group)
    }
}

#[derive(Error, Debug)]
pub enum BindGroupError {
    #[error("Entry `{0}` not found in `BindGroupLayouts`")]
    MissingLayout(Box<str>)
}


// Currently only persistent bind groups are supported
#[derive(Default, Deref, DerefMut, Index, IndexMut)]
pub struct BindGroups {
    bind_groups: Registry<BindGroups>
}

impl RegistryTag for BindGroups {
    const NAME: &str = "BindGroups";
    type Key = Box<str>;
    type Value = wgpu::BindGroup;
}


pub struct Binding(pub u32);

pub struct BindingEntry {
    pub binding: u32,
    pub resource: BindingResource
}

pub enum BindingResource {
    Buffer {
        buffer: Handle<Buffers>,
        offset: BufferAddress,
        size: Option<BufferSize>
    },
    TextureView(Handle<Textures>),
    Sampler(Handle<Samplers>)
}


impl Binding {
    #[inline]
    pub fn buffer(self, buffer: Handle<Buffers>) -> BindingEntry {
        BindingEntry {
            binding: self.0,
            resource: BindingResource::Buffer {
                buffer,
                offset: 0,
                size: None
            }
        }
    }

    #[inline]
    pub fn texture_view(self, view: Handle<Textures>) -> BindingEntry {
        BindingEntry {
            binding: self.0,
            resource: BindingResource::TextureView(view)
        }
    }

    #[inline]
    pub fn sampler(self, sampler: Handle<Samplers>) -> BindingEntry {
        BindingEntry {
            binding: self.0,
            resource: BindingResource::Sampler(sampler)
        }
    }
}

impl BindingEntry {
    pub(crate) fn to_wgpu<'r>(
        &self,
        resources: &'r RenderResources
    ) -> wgpu::BindGroupEntry<'r> {
        let resource = match self.resource {
            BindingResource::Buffer {
                buffer,
                offset,
                size
            } => wgpu::BindingResource::Buffer(BufferBinding {
                buffer: &resources[buffer],
                offset,
                size
            }),
            BindingResource::TextureView(handle) => {
                wgpu::BindingResource::TextureView(&resources[handle])
            }
            BindingResource::Sampler(handle) => {
                wgpu::BindingResource::Sampler(&resources[handle])
            }
        };
        wgpu::BindGroupEntry {
            binding: self.binding,
            resource
        }
    }
}
