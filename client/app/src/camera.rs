use starflow_math::{
    camera::{self, proj::PerspectiveProj},
    direction::Dir3,
    matrix::Mat4,
    vector::Vec3
};
use starflow_utils::default;

use crate::render::IntoExtracted;


#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub up: Dir3,
    pub dir: Dir3,
    pub proj: PerspectiveProj<f32>
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            eye: Vec3::ZERO,
            up: Dir3::new_unchecked(Vec3::Y),
            dir: Dir3::new_unchecked(Vec3::NEG_Z),
            proj: default()
        }
    }
}

impl Camera {
    pub fn left(&self) -> Dir3 { Dir3::new_normalize(self.up.cross(*self.dir)) }

    pub fn to_view(&self) -> Mat4 {
        camera::view::look_to_mat4(self.eye, *self.dir, *self.up)
    }

    pub fn to_view_proj(&self) -> Mat4 { self.proj.to_mat4() * self.to_view() }
}


#[repr(C)]
#[derive(Default, Clone, Copy, PartialEq, Debug, encase::ShaderType)]
pub struct ExtractedCamera {
    pub view_proj: Mat4,
    pub inv_view_proj: Mat4,
    pub position: Vec3
}

impl IntoExtracted for Camera {
    type Extracted = ExtractedCamera;

    fn extract(&self) -> Self::Extracted {
        let view_proj = self.to_view_proj();
        Self::Extracted {
            view_proj,
            inv_view_proj: view_proj.inverse(),
            position: self.eye
        }
    }
}
