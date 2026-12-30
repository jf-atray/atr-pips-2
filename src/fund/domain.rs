use std::{default, sync, time::*};

use wgpu::{Instance, InstanceDescriptor, RequestAdapterOptions, Surface, SurfaceTarget};
use winit::{event_loop::{self, ActiveEventLoop}, window::Window};

use crate::fund::{gpu::Gpu, os::DisplayInformation};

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
    pub async fn solve(self, window: &sync::Arc<Window>, _info: &DisplayInformation, event_loop: &ActiveEventLoop) -> () {
        let domain = self.domain;
        let gpu = match &mut domain.gpu {
            Some(gpu) => gpu,
            None => domain.gpu.insert({
                let heaped = Box::new(event_loop.owned_display_handle());
                let desc = InstanceDescriptor {
                    ..InstanceDescriptor::new_with_display_handle(heaped)
                };
                let instance = Instance::new(desc);

                let surface = instance.create_surface(SurfaceTarget::from_window_without_display(window.clone()) ).unwrap();
                let options = RequestAdapterOptions {
                    compatible_surface: Some(&surface),
                    ..Default::default()
                };
                let adapter = instance.request_adapter(&options).await.unwrap();

                Gpu {
                    instance,
                    adapter,
                    surface,
                }
            }),
        };
    }
}

impl Domain {
    pub async fn solve_frame(&mut self, window: &sync::Arc<Window>, info: &super::os::DisplayInformation, event_loop: &winit::event_loop::ActiveEventLoop) -> () {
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
            frame.solve(window, info, event_loop).await;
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
