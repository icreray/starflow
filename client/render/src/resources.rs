use std::num::{NonZeroU32, NonZeroU64};

pub use wgpu::{
    AddressMode, BufferAddress, BufferUsages, CompareFunction, FilterMode,
    MipmapFilterMode, QueueWriteBufferView, SamplerBorderColor, TextureFormat,
    TextureUsages
};

use wgpu::{Device, Extent3d, Queue, TextureDimension};

use starflow_utils::{
    Size2,
    collections::{Handle, Registry},
    default, define_registry, impl_multiregistry_index, impl_multiregistry_index_mut,
    mark_as_multiregistry
};

use crate::{
    asset::BindGroupLayouts,
    bind_group::{BindGroups, BindingEntry},
    surface::Surface
};


pub struct RenderResourcesInit<'a> {
    pub(crate) device: &'a Device,
    pub(crate) resources: &'a mut RenderResources,
    pub surface: &'a Surface
}

impl<'a> RenderResourcesInit<'a> {
    pub fn create_buffer(
        &mut self,
        key: &'static str,
        desc: &BufferDescriptor
    ) -> Handle<Buffers> {
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(key),
            size: desc.size,
            usage: desc.usage,
            mapped_at_creation: desc.mapped_at_creation
        });
        self.resources.buffers.set(key, buffer)
    }

    pub fn create_texture(
        &mut self,
        key: &'static str,
        desc: &TextureDescriptor
    ) -> Handle<Textures> {
        let (dimension, size) = desc.size.to_dim_and_extent3d();
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(key),
            size,
            mip_level_count: desc.mip_level_count,
            sample_count: desc.sample_count,
            dimension,
            format: desc.format,
            usage: desc.usage,
            view_formats: &[],
            texture_binding_view_dimension: None
        });
        let view = texture.create_view(&default());
        self.resources.textures.set(key, view)
    }

    pub fn create_sampler(
        &mut self,
        key: &'static str,
        desc: &SamplerDescriptor
    ) -> Handle<Samplers> {
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(key),
            address_mode_u: desc.address_mode_u,
            address_mode_v: desc.address_mode_v,
            address_mode_w: desc.address_mode_w,
            mag_filter: desc.mag_filter,
            min_filter: desc.min_filter,
            mipmap_filter: desc.mipmap_filter,
            lod_min_clamp: desc.lod_min_clamp,
            lod_max_clamp: desc.lod_max_clamp,
            compare: desc.compare,
            anisotropy_clamp: desc.anisotropy_clamp,
            border_color: desc.border_color
        });
        self.resources.samplers.set(key, sampler)
    }
}


#[derive(Default)]
pub struct RenderResources {
    buffers: Registry<Buffers>,
    textures: Registry<Textures>,
    samplers: Registry<Samplers>
}

define_registry!(pub Buffers<&'static str, wgpu::Buffer>);
define_registry!(pub Textures<&'static str, wgpu::TextureView>);
define_registry!(pub Samplers<&'static str, wgpu::Sampler>);

mark_as_multiregistry!(RenderResources {
    Buffers => self.buffers,
    Textures => self.textures,
    Samplers => self.samplers
});

impl_multiregistry_index!(RenderResources);
impl_multiregistry_index_mut!(RenderResources);


// Buffer

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BufferDescriptor {
    pub size: BufferAddress,
    pub usage: BufferUsages,
    pub mapped_at_creation: bool
}


// Texture

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TextureDescriptor {
    pub size: TextureSize,
    pub mip_level_count: u32,
    pub sample_count: u32,
    pub format: TextureFormat,
    pub usage: TextureUsages
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TextureSize {
    D1 {
        width: u32
    },
    D2 {
        width: u32,
        height: u32,
        array_layers: u32
    },
    D3 {
        width: u32,
        height: u32,
        depth: u32
    }
}

impl TextureSize {
    pub fn to_dim_and_extent3d(self) -> (TextureDimension, Extent3d) {
        match self {
            TextureSize::D1 { width } => (TextureDimension::D1, Extent3d {
                width,
                height: 1,
                depth_or_array_layers: 1
            }),
            TextureSize::D2 {
                width,
                height,
                array_layers
            } => (TextureDimension::D2, Extent3d {
                width,
                height,
                depth_or_array_layers: array_layers
            }),
            TextureSize::D3 {
                width,
                height,
                depth
            } => (TextureDimension::D3, Extent3d {
                width,
                height,
                depth_or_array_layers: depth
            })
        }
    }
}

impl From<Size2<u32>> for TextureSize {
    fn from(size: Size2<u32>) -> Self {
        Self::D2 {
            width: size.width,
            height: size.height,
            array_layers: 1
        }
    }
}

impl From<Size2<NonZeroU32>> for TextureSize {
    fn from(size: Size2<NonZeroU32>) -> Self {
        Self::D2 {
            width: size.width.get(),
            height: size.height.get(),
            array_layers: 1
        }
    }
}


// Sampler

#[derive(Clone, PartialEq, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SamplerDescriptor {
    pub address_mode_u: AddressMode,
    pub address_mode_v: AddressMode,
    pub address_mode_w: AddressMode,
    pub mag_filter: FilterMode,
    pub min_filter: FilterMode,
    pub mipmap_filter: MipmapFilterMode,
    pub lod_min_clamp: f32,
    pub lod_max_clamp: f32,
    pub compare: Option<CompareFunction>,
    pub anisotropy_clamp: u16,
    pub border_color: Option<SamplerBorderColor>
}

impl Default for SamplerDescriptor {
    fn default() -> Self {
        Self {
            address_mode_u: default(),
            address_mode_v: default(),
            address_mode_w: default(),
            mag_filter: default(),
            min_filter: default(),
            mipmap_filter: default(),
            lod_min_clamp: 0.0,
            lod_max_clamp: 32.0,
            compare: None,
            anisotropy_clamp: 1,
            border_color: None
        }
    }
}


// Prepare

pub struct PrepareContext<'a> {
    pub resources: &'a mut RenderResources,
    pub(crate) bind_groups: &'a mut BindGroups,
    pub(crate) bind_group_layouts: &'a Registry<BindGroupLayouts>,
    pub(crate) device: &'a Device,
    pub(crate) queue: &'a Queue,
    pub(crate) surface: &'a mut Surface
}

impl<'a> PrepareContext<'a> {
    pub fn write_buffer(
        &self,
        buffer: Handle<Buffers>,
        offset: BufferAddress,
        data: &[u8]
    ) {
        self.queue
            .write_buffer(&self.resources[buffer], offset, data);
    }

    pub fn write_buffer_with<W>(&self, buffer: Handle<Buffers>, writer: W)
    where W: Fn(QueueWriteBufferView) {
        let buffer = &self.resources[buffer];
        let size = buffer.size();

        if let Some(view) =
            self.queue
                .write_buffer_with(buffer, 0, NonZeroU64::new(size).unwrap())
        // TODO: Return error instead of unwrap
        {
            writer(view);
        }
    }

    #[cfg(feature = "encase")]
    pub fn write_uniform_buffer<T>(&self, buffer: Handle<Buffers>, value: &T)
    where T: encase::ShaderType + encase::internal::WriteInto {
        if let Some(mut view) =
            self.queue
                .write_buffer_with(&self.resources[buffer], 0, value.size())
        {
            encase::UniformBuffer::new(WriteOnlyBuffer(view.slice(..)))
                .write(value)
                .unwrap();
        }
    }

    pub fn resize_texture(&mut self, texture: Handle<Textures>, new_size: TextureSize) {
        let (dimension, size) = new_size.to_dim_and_extent3d();
        let texture = &mut self.resources[texture];
        let old_texture = texture.texture();
        let new_texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None, // TODO: Add way to restore labels
            size,
            mip_level_count: old_texture.mip_level_count(),
            sample_count: old_texture.sample_count(),
            dimension,
            format: old_texture.format(),
            usage: old_texture.usage(),
            view_formats: &[],
            texture_binding_view_dimension: old_texture.texture_binding_view_dimension()
        });
        *texture = new_texture.create_view(&default());
    }

    pub fn resize_surface(&mut self, new_size: Size2<NonZeroU32>) {
        self.surface.resize(self.device, new_size);
    }

    pub fn recreate_bind_group(
        &mut self,
        bind_group: Handle<BindGroups>,
        layout: Handle<BindGroupLayouts>,
        entries: &[BindingEntry]
    ) {
        let layout = &self.bind_group_layouts[layout];
        let entries: Box<_> = entries.iter().map(|e| e.to_wgpu(self.resources)).collect();
        self.bind_groups[bind_group] =
            self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None, // TODO: Add way to preserve handles
                layout,
                entries: &entries
            });
    }
}

#[cfg(feature = "encase")]
struct WriteOnlyBuffer<'a>(wgpu::WriteOnly<'a, [u8]>);

#[cfg(feature = "encase")]
impl<'a> encase::internal::BufferMut for WriteOnlyBuffer<'a> {
    fn capacity(&self) -> usize { self.0.len() }
    fn write<const N: usize>(&mut self, offset: usize, val: &[u8; N]) {
        self.write_slice(offset, val);
    }
    fn write_slice(&mut self, offset: usize, val: &[u8]) {
        self.0
            .slice(offset..offset + val.len())
            .copy_from_slice(val);
    }
}
