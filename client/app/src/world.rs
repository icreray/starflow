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
    pub fn extract(&self, state: &mut RenderState) {
        state.camera = self.camera.extract();
    }
}
