use crate::{
    camera::Camera,
    render::{IntoExtracted, RenderState}
};


#[derive(Default)]
pub struct World {
    camera: Camera
}

impl World {
    pub fn extract(&self, state: &mut RenderState) {
        state.camera = self.camera.extract();
    }
}
