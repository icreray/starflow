use starflow_render::{bind_group::Binding, resources};
use starflow_utils::default;
use starflow_voxel::{ChunkHeader, Voxel, VoxelWorld};
use starflow_window::WindowEvents;

use crate::{
    camera::ExtractedCamera,
    render::RendererHandles,
    world::{ExtractedVoxelWorld, ExtractedVoxelWorldParams}
};


pub struct RenderState {
    handles: RendererHandles,
    pub camera: ExtractedCamera,
    pub voxel_world_params: ExtractedVoxelWorldParams,
    pub voxels: ExtractedVoxelWorld
}

impl RenderState {
    pub fn new(handles: RendererHandles) -> Self {
        Self {
            handles,
            camera: default(),
            voxel_world_params: default(),
            voxels: default()
        }
    }

    pub fn prepare(
        &mut self,
        mut prepare: resources::PrepareContext<'_>,
        events: &WindowEvents
    ) {
        let res = &self.handles.resources;
        let bind = &self.handles.bind_groups;

        prepare.write_uniform_buffer(res.camera, &self.camera);

        // FIXME: May be written once
        prepare.write_buffer(
            res.voxel_world_params,
            0,
            bytemuck::bytes_of(&self.voxel_world_params)
        );

        if let Some(event) = &events.resized {
            let new_size = event.new_size.max_each(1).try_cast().unwrap();
            prepare.resize_surface(new_size);
            prepare.resize_texture(res.frame, new_size.into());
            prepare.recreate_bind_group(bind.frame_output, bind.frame_output_layout, &[
                Binding(0).texture_view(res.frame)
            ]);
            prepare.recreate_bind_group(bind.frame_input, bind.frame_input_layout, &[
                Binding(0).texture_view(res.frame),
                Binding(1).sampler(res.frame_sampler)
            ]);
        }
        let voxels = &self.voxels;
        if !self.voxels.dirty_chunks.is_empty() {
            prepare.write_buffer_with(res.voxel_occupancy, |mut view| {
                for (chunk_id, chunk) in voxels.dirty_chunks.iter() {
                    const OCCUPANCY_SIZE: usize = VoxelWorld::CHUNK_VOXEL_COUNT / 8;
                    let offset = usize::from(*chunk_id) * OCCUPANCY_SIZE;
                    let occupancy =
                        bytemuck::cast_slice::<_, u8>(&chunk.occupancy.as_raw_slice());
                    view.slice(offset..offset + occupancy.len())
                        .copy_from_slice(occupancy);
                }
            });
            prepare.write_buffer_with(res.voxel_chunks, |mut view| {
                for (chunk_id, chunk) in voxels.dirty_chunks.iter() {
                    const VOXELS_SIZE: usize =
                        VoxelWorld::CHUNK_VOXEL_COUNT * size_of::<Voxel>();
                    let offset = usize::from(*chunk_id) * VOXELS_SIZE;
                    let voxels = bytemuck::bytes_of(&chunk.voxels);
                    view.slice(offset..offset + voxels.len())
                        .copy_from_slice(voxels);
                }
            });
        }
        if !self.voxels.dirty_headers.is_empty() {
            prepare.write_buffer_with(res.voxel_headers, |mut view| {
                for (lod, map_id, header) in voxels.dirty_headers.iter() {
                    let offset = (*lod as usize * VoxelWorld::MAP_CHUNK_COUNT
                        + usize::from(*map_id))
                        * size_of::<ChunkHeader>();
                    let header = bytemuck::bytes_of(header);
                    view.slice(offset..offset + header.len())
                        .copy_from_slice(header);
                }
            });
        }
    }
}


pub trait IntoExtracted {
    type Extracted;
    fn extract(&self) -> Self::Extracted;
}
