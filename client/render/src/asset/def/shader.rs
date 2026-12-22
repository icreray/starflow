use crate::asset::{
    CreationContext, Shaders,
    def::{Definition, ResultOf}
};


#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Shader {
    pub source: String
}

impl Shader {
    pub fn from_source(source: impl Into<String>) -> Self {
        Self {
            source: source.into()
        }
    }
}

impl Definition for Shader {
    type Tag = Shaders;

    fn build(&self, key: &str, ctx: &mut CreationContext<'_>) -> ResultOf<Self> {
        Ok(ctx
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(key),
                source: wgpu::ShaderSource::Wgsl(self.source.as_str().into())
            }))
    }
}
