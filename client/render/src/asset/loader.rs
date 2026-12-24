use std::marker::PhantomData;

use starflow_utils::{
    collections::{Handle, HasRegistry},
    default
};
use wesl::{
    Compiler,
    resolver::VirtualResolver,
    syntax::{ModulePath, PathOrigin}
};
use wgpu::{ShaderModuleDescriptor, ShaderSource};

use crate::asset::{self, CreationContext, RenderAssets, Shaders, def};


pub struct Loader<'a, S: stage::LoaderStage<'a> = stage::Shader> {
    context: CreationContext<'a>,
    meta: S::Meta,
    _stage: PhantomData<fn() -> S>
}

impl<'a, S: stage::LoaderStage<'a>> Loader<'a, S> {
    pub(crate) fn new(context: CreationContext<'a>) -> Self {
        Self {
            context,
            meta: default(),
            _stage: PhantomData
        }
    }

    pub fn load<D: def::Definition>(
        &mut self,
        key: impl Into<asset::Key>,
        definition: &D
    ) -> def::HandleResultOf<D>
    where
        RenderAssets: HasRegistry<D::Tag>,
        S: stage::CanLoad<D::Tag>
    {
        let key = key.into();
        let asset = definition.build(&key, &mut self.context)?;
        Ok(self.context.assets.get_registry_mut().set(key, asset))
    }
}

pub struct ShaderLoader<'a> {
    compiler: Compiler<VirtualResolver<'a>>
}

impl<'a> Default for ShaderLoader<'a> {
    fn default() -> Self {
        Self {
            compiler: Compiler::default().with_resolver(default())
        }
    }
}


impl<'a> Loader<'a, stage::Shader> {
    pub fn next(self) -> Loader<'a, stage::BindGroupLayout> { Loader::new(self.context) }

    pub fn add_shader_module(&mut self, key: &str, source: &str) {
        let path = Self::key_to_path(key);
        self.meta
            .compiler
            .resolver
            .add_module(path.clone(), source.to_owned().into());
    }

    pub fn load_shader(
        &mut self,
        key: impl Into<asset::Key>
    ) -> asset::Result<Handle<Shaders>> {
        let key = key.into();
        let path = Self::key_to_path(&key);
        let source = self.meta.compiler.compile_module(&path)?.to_string();
        let shader = self
            .context
            .device
            .create_shader_module(ShaderModuleDescriptor {
                label: Some(&key),
                source: ShaderSource::Wgsl(source.into())
            });
        Ok(self.context.assets.shaders.set(key, shader))
    }

    fn key_to_path(key: &str) -> ModulePath {
        ModulePath {
            origin: PathOrigin::Absolute,
            components: key.split("/").map(str::to_owned).collect()
        }
    }
}

impl<'a> Loader<'a, stage::BindGroupLayout> {
    pub fn next(self) -> Loader<'a, stage::PipelineLayout> { Loader::new(self.context) }
}

impl<'a> Loader<'a, stage::PipelineLayout> {
    pub fn next(self) -> Loader<'a, stage::Pipeline> { Loader::new(self.context) }
}


pub mod stage {
    use starflow_utils::collections::HasRegistry;

    use crate::asset::{
        BindGroupLayouts, ComputePipelines, PipelineLayouts, RenderAssets,
        RenderPipelines, Tag, loader::ShaderLoader
    };

    pub trait LoaderStage<'a>: sealed::Sealed {
        type Meta: Default;
    }

    pub trait CanLoad<T: Tag>: sealed::Sealed
    where RenderAssets: HasRegistry<T>
    {
    }

    macro_rules! define_loader_stages {
        ($($stage:ident { meta: $meta:ty, can_load: [$($tag:ty),*] })+) => {
            $(
                pub enum $stage {}
                impl sealed::Sealed for $stage {}
                impl<'a> LoaderStage<'a> for $stage {
                    type Meta = $meta;
                }
                $(
                    impl CanLoad<$tag> for $stage {}
                )*
            )*
        };
    }

    define_loader_stages!(
        Shader { meta: ShaderLoader<'a>, can_load: [] }
        BindGroupLayout { meta: (), can_load: [BindGroupLayouts] }
        PipelineLayout { meta: (), can_load: [PipelineLayouts] }
        Pipeline { meta: (), can_load: [RenderPipelines, ComputePipelines] }
    );

    mod sealed {
        pub trait Sealed {}
    }
}
