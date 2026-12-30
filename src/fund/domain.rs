use std::{default, sync, time::*};

use wgpu::{Instance, InstanceDescriptor, RequestAdapterOptions, Surface, SurfaceTarget};
use winit::{event_loop::{self, ActiveEventLoop}, window::Window};

use crate::fund::{gpu::Gpu, os::{DisplayInformation, GpuView}};

#[derive(Debug)]
pub struct Domain {
    pub user: User,
    pub solvers: Solvers,
    pub ecs: Ecs,
    pub gpu: Option<Gpu>,
    pub scheduler: FrameScheduler,
}
impl Domain {
    pub fn new() -> Self {
        let user = User::default();
        let solvers = Solvers::default();
        let ecs = Ecs::default();
        let gpu = None;
        let scheduler = FrameScheduler::new();
        Self {
            user,
            solvers,
            ecs,
            gpu,
            scheduler,
        }
    }
}

#[derive(Clone, Debug)]
pub struct FrameScheduler {
    pub user: FrameSchedulerElement,
    pub solvers: FrameSchedulerElement,
    pub ecs: FrameSchedulerElement,
    pub gpu: FrameSchedulerElement,
}
impl FrameScheduler {
    pub fn new() -> Self {
        Self {
            user: FrameSchedulerElement::new_distant_past(),
            solvers: FrameSchedulerElement::new_distant_past(),
            ecs: FrameSchedulerElement::new_distant_past(),
            gpu: FrameSchedulerElement::new_distant_past(),
        }
    }
    pub fn increment(&mut self) {
        self.user.increment();
        self.solvers.increment();
        self.ecs.increment();
        self.gpu.increment();
    }
}

#[derive(Clone, Debug)]
pub struct FrameSchedulerElement {
    frames_since: usize,
    last_solve: Instant,
}
impl FrameSchedulerElement {
    pub fn new_distant_past() -> Self {
        let frames_since = usize::MAX;
        let last_solve = Instant::now() - Duration::from_hours(1);
        Self {
            frames_since,
            last_solve,
        }
    }
    pub fn increment(&mut self) {
        self.frames_since += 1;
    }
    pub fn reset_now(&mut self) {
        self.last_solve = Instant::now();
        self.frames_since = 0;
    }
}

#[derive(Default, Clone, Debug)]
pub struct User {}

#[derive(Default, Clone, Debug)]
pub struct Solvers {}

#[derive(Default, Clone, Debug)]
pub struct Ecs {}

pub struct EcsFrame<'frame> {
    domain: &'frame mut Domain,
}
impl<'frame> EcsFrame<'frame> {
    pub fn new(domain: &'frame mut Domain) -> Self {
        Self { domain }
    }
    pub fn solve(self) -> () {}
}
pub struct SolversFrame<'frame> {
    domain: &'frame mut Domain,
}
impl<'frame> SolversFrame<'frame> {
    pub fn new(domain: &'frame mut Domain) -> Self {
        Self { domain }
    }
    pub fn solve(self) -> () {}
}
pub struct UserFrame<'frame> {
    domain: &'frame mut Domain,
}
impl<'frame> UserFrame<'frame> {
    pub fn new(domain: &'frame mut Domain) -> Self {
        Self { domain }
    }
    pub fn solve(self) -> () {}
}
pub struct GpuFrame<'frame> {
    domain: &'frame mut Domain,
}
impl<'frame> GpuFrame<'frame> {
    pub fn new(domain: &'frame mut Domain) -> Self {
        Self { domain }
    }
    pub fn solve(self, gpu: &mut GpuView<'_>) -> () {
        let domain = self.domain;

        domain.gpu.get_or_insert_with(|| {
            Gpu { 
            }
        });


        let surface_texture = match gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Timeout => return,
            wgpu::CurrentSurfaceTexture::Occluded => return,
            wgpu::CurrentSurfaceTexture::Outdated => return,
            wgpu::CurrentSurfaceTexture::Lost => return,
            wgpu::CurrentSurfaceTexture::Validation => return,
        };
        //we this is just an Arc<> not bad
        //let queue = gpu.device.queue();

        gpu.device.queue().present(surface_texture);
    }
}

impl Domain {
    pub async fn solve_frame(&mut self, gpu: &mut GpuView<'_>, event_loop: &winit::event_loop::ActiveEventLoop) -> () {
        //naive solve everything every repaint
        if self.scheduler.ecs.frames_since >= 1 {
            let frame = EcsFrame::new(self);
            frame.solve();
            self.scheduler.ecs.reset_now();
        }
        if self.scheduler.solvers.frames_since >= 1 {
            let frame = SolversFrame::new(self);
            frame.solve();
            self.scheduler.ecs.reset_now();
        }
        if self.scheduler.gpu.frames_since >= 1 {
            let frame = GpuFrame::new(self);
            frame.solve(gpu);
            self.scheduler.ecs.reset_now();
        }
        if self.scheduler.user.frames_since >= 1 {
            let frame = UserFrame::new(self);
            frame.solve();
            self.scheduler.ecs.reset_now();
        }
        self.scheduler.increment();
    }
}
