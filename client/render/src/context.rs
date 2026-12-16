use wgpu::{
    DeviceDescriptor, InstanceDescriptor, InstanceFlags, RequestAdapterOptions, Trace
};

use starflow_utils::default;

use crate::{
    RendererCreateError, RendererSettings,
    surface::{Surface, SurfaceTarget}
};


#[derive(Debug)]
pub(crate) struct GpuContext {
    #[allow(unused)]
    pub(crate) instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue
}


impl GpuContext {
    pub(crate) async fn try_new_with_surface(
        settings: RendererSettings,
        target: impl Into<SurfaceTarget>
    ) -> Result<(Self, Surface), RendererCreateError> {
        let instance = wgpu::Instance::new(InstanceDescriptor {
            backends: settings.backends,
            flags: InstanceFlags::empty(),
            memory_budget_thresholds: default(),
            backend_options: default(),
            display: None
        });

        let SurfaceTarget { inner, size } = target.into();
        let surface = instance.create_surface(inner)?;

        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                apply_limit_buckets: false
            })
            .await
            .map_err(|_| RendererCreateError::RequestAdapter)?;

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: None,
                required_features: settings.required_features,
                required_limits: settings.required_limits,
                default_queue: default(),
                experimental_features: default(),
                memory_hints: settings.memory_hints,
                trace: Trace::Off
            })
            .await
            .map_err(|_| RendererCreateError::RequestDevice)?;

        let context = GpuContext {
            instance,
            adapter,
            device,
            queue
        };
        let surface = Surface::configured(&context, surface, size)?;

        Ok((context, surface))
    }
}
