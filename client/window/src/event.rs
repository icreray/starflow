use starflow_utils::Size2;


// FIXME: This draft implementation
#[derive(Default)]
pub struct WindowEvents {
    pub resized: Option<WindowResized>
}

pub struct WindowResized {
    pub new_size: Size2<u32>
}
