use starflow_render::resources;
use starflow_utils::default;
use starflow_window::WindowEvents;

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

    pub fn prepare(
        &self,
        mut prepare: resources::PrepareContext<'_>,
        events: &WindowEvents
    ) {
        prepare.write_uniform_buffer(self.resources.camera, &self.camera);
        if let Some(event) = &events.resized {
            let new_size = event.new_size.max_each(1).try_cast().unwrap();

            prepare.resize_surface(new_size);
            prepare.resize_texture(self.resources.frame, new_size.into());
        }
    }
}


pub trait IntoExtracted {
    type Extracted;
    fn extract(&self) -> Self::Extracted;
}
