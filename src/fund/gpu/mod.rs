use wgpu::{Adapter, Instance, Surface};

//not always a real gpu of course
#[derive(Debug)]
pub struct Gpu {
    pub instance: Instance,
    pub adapter: Adapter,
    pub surface: Surface<'static>,
}
