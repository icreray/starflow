use starflow_window::WindowEvents;

use crate::{
    camera::Camera,
    render::{IntoExtracted, RenderState},
    voxel::VoxelWorld
};


#[derive(Default)]
pub struct World {
    pub camera: Camera,
    pub voxels: VoxelWorld
}

impl World {
    pub fn update(&mut self, events: &WindowEvents) {
        if let Some(event) = &events.resized {
            let aspect = event.new_size.width as f32 / event.new_size.height as f32;
            self.camera.proj.aspect = aspect;
        }
    }

    pub fn extract(&self, state: &mut RenderState) {
        state.camera = self.camera.extract();
    }
}
