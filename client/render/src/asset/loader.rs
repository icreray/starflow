use std::marker::PhantomData;

use starflow_utils::collections::HasRegistry;

use crate::asset::{CreationContext, Key, RenderAssets, def};


pub struct Loader<'a, S: def::Definition>
where RenderAssets: HasRegistry<S::Tag>
{
    context: CreationContext<'a>,
    _stage: PhantomData<fn() -> S>
}

impl<'a, S: def::Definition> Loader<'a, S>
where RenderAssets: HasRegistry<S::Tag>
{
    pub(crate) fn new(context: CreationContext<'a>) -> Self {
        Self {
            context,
            _stage: PhantomData
        }
    }

    pub fn load(
        &mut self,
        key: impl Into<Key>,
        definition: &S
    ) -> def::HandleResultOf<S> {
        let key = key.into();
        let asset = definition.build(&key, &mut self.context)?;
        Ok(self.context.assets.get_registry_mut().set(key, asset))
    }
}

impl<'a> Loader<'a, def::Shader> {
    pub fn next(self) -> Loader<'a, def::BindGroupLayout> {
        // TODO: compile shaders into package
        Loader::new(self.context)
    }
}

impl<'a> Loader<'a, def::BindGroupLayout> {
    pub fn next(self) -> Loader<'a, def::PipelineLayout> { Loader::new(self.context) }
}

impl<'a> Loader<'a, def::PipelineLayout> {
    pub fn next(self) -> Loader<'a, def::RenderPipeline> { Loader::new(self.context) }
}

impl<'a> Loader<'a, def::RenderPipeline> {
    pub fn next(self) -> Loader<'a, def::ComputePipeline> { Loader::new(self.context) }
}
