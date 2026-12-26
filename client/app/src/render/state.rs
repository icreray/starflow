use starflow_render::resources;
use starflow_utils::default;

use crate::{camera::ExtractedCamera, render::ResourceHandles};


pub struct RenderState {
    resources: ResourceHandles,
    pub camera: ExtractedCamera
}

impl RenderState {
    pub fn with_resources(resources: ResourceHandles) -> Self {
        Self {
            resources,
            camera: default()
        }
    }

    pub fn prepare(&self, prepare: resources::PrepareContext<'_>) {
        prepare.write_uniform_buffer(self.resources.camera, &self.camera);
    }
}


pub trait IntoExtracted {
    type Extracted;
    fn extract(&self) -> Self::Extracted;
}
