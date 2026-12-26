use starflow_render::{bind_group::Binding, resources};
use starflow_utils::default;
use starflow_window::WindowEvents;

use crate::{camera::ExtractedCamera, render::RendererHandles, voxel::VoxelWorld};


pub struct RenderState {
    handles: RendererHandles,
    pub camera: ExtractedCamera,
    uploaded_revision: Option<u64>
}

impl RenderState {
    pub fn new(handles: RendererHandles) -> Self {
        Self {
            handles,
            camera: default(),
            uploaded_revision: None
        }
    }

    pub fn prepare(
        &mut self,
        mut prepare: resources::PrepareContext<'_>,
        events: &WindowEvents,
        world: &VoxelWorld
    ) {
        let res = &self.handles.resources;
        let bind = &self.handles.bind_groups;

        prepare.write_uniform_buffer(res.camera, &self.camera);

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

        // Upload voxel data only when modified.
        if self.uploaded_revision == Some(world.revision()) {
            return;
        }

        prepare.write_buffer(res.brick_map, 0, bytemuck::cast_slice(world.page_table()));

        if !world.brick_pool().is_empty() {
            prepare.write_buffer(
                res.brick_pool,
                0,
                bytemuck::cast_slice(world.brick_pool())
            );
        }

        let origin = world.origin().extend(0);

        prepare.write_buffer(res.clip_params, 0, bytemuck::cast_slice(&[origin]));

        self.uploaded_revision = Some(world.revision());
    }
}


pub trait IntoExtracted {
    type Extracted;
    fn extract(&self) -> Self::Extracted;
}
