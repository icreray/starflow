pub use wgpu::{BindGroupEntry, BindingResource, BufferBinding};

use derive_more::{Deref, DerefMut, Index};
use thiserror::Error;
use wgpu::{BindGroupDescriptor, Buffer, Device, Sampler, TextureView};

use starflow_utils::collections::{Handle, Registry, RegistryTag};

use crate::{asset::BindGroupLayouts, resources::RenderResources};


pub struct BindGroupInit<'a> {
    pub resources: &'a RenderResources,
    pub(crate) device: &'a Device,
    pub(crate) bind_groups: &'a mut BindGroups,
    pub(crate) layouts: &'a Registry<BindGroupLayouts>
}

impl<'a> BindGroupInit<'a> {
    pub fn create<'desc>(
        &mut self,
        key: impl Into<Box<str>>,
        entries: &'desc [BindGroupEntry<'desc>]
    ) -> Result<Handle<BindGroups>, BindGroupError> {
        let key = key.into();
        // Can't use ok_or_else here because of borrow checker
        let Some(layout) = self.layouts.get(&key)
        else {
            return Err(BindGroupError::MissingLayout(key));
        };
        let bind_group = self.device.create_bind_group(&BindGroupDescriptor {
            label: Some(&key),
            layout,
            entries
        });
        Ok(self.bind_groups.set(key, bind_group))
    }
}

#[derive(Error, Debug)]
pub enum BindGroupError {
    #[error("Entry `{0}` not found in `BindGroupLayouts`")]
    MissingLayout(Box<str>)
}


// Currently only persistent bind groups are supported
#[derive(Default, Deref, DerefMut, Index)]
pub struct BindGroups {
    bind_groups: Registry<BindGroups>
}

impl RegistryTag for BindGroups {
    const NAME: &str = "BindGroups";
    type Key = Box<str>;
    type Value = wgpu::BindGroup;
}


pub struct Binding(pub u32);

impl Binding {
    #[inline]
    pub fn buffer<'a>(self, buffer: &'a Buffer) -> BindGroupEntry<'a> {
        BindGroupEntry {
            binding: self.0,
            resource: BindingResource::Buffer(BufferBinding {
                buffer,
                offset: 0,
                size: None
            })
        }
    }

    #[inline]
    pub fn texture_view<'a>(self, view: &'a TextureView) -> BindGroupEntry<'a> {
        BindGroupEntry {
            binding: self.0,
            resource: BindingResource::TextureView(view)
        }
    }

    #[inline]
    pub fn sampler<'a>(self, sampler: &'a Sampler) -> BindGroupEntry<'a> {
        BindGroupEntry {
            binding: self.0,
            resource: BindingResource::Sampler(sampler)
        }
    }
}
