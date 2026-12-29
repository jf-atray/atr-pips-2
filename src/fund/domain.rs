use std::{time::*};

use crate::fund::gpu::Gpu;

#[derive(Clone, Debug)]
pub struct Domain {
    pub user: User,
    pub solvers: Solvers,
    pub ecs: Ecs,
    pub gpu: Gpu,
    pub scheduler: FrameScheduler,
}
impl Domain {
    pub fn new() -> Self {
        let user = User::default();
        let solvers = Solvers::default();
        let ecs = Ecs::default();
        let gpu = Gpu::default();
        let scheduler = FrameScheduler::new();
        Self { user, solvers, ecs, gpu, scheduler }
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
        Self { frames_since, last_solve }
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
pub struct User {

}

#[derive(Default, Clone, Debug)]
pub struct Solvers {

}

#[derive(Default, Clone, Debug)]
pub struct Ecs {

}

pub struct EcsFrame<'frame> {
    domain: &'frame Domain,
}
impl<'frame> EcsFrame<'frame> {
    pub fn new(domain: &'frame mut Domain) -> Self {
        Self { domain }
    }
    pub fn solve(self) -> () {

    }
}
pub struct SolversFrame<'frame> {
    domain: &'frame Domain,
}
impl<'frame> SolversFrame<'frame> {
    pub fn new(domain: &'frame mut Domain) -> Self {
        Self { domain }
    }
    pub fn solve(self) -> () {

    }
}
pub struct UserFrame<'frame> {
    domain: &'frame Domain,
}
impl<'frame> UserFrame<'frame> {
    pub fn new(domain: &'frame mut Domain) -> Self {
        Self { domain }
    }
    pub fn solve(self) -> () {

    }
}
pub struct GpuFrame<'frame> {
    domain: &'frame Domain,
}
impl<'frame> GpuFrame<'frame> {
    pub fn new(domain: &'frame mut Domain) -> Self {
        Self { domain }
    }
    pub fn solve(self) -> () {

    }
}

impl Domain {
    pub fn solve_frame(&mut self) -> () {
        //naive solve everything every repaint
        if true || self.scheduler.ecs.frames_since >= 1 {
            let frame = EcsFrame::new(self);
            frame.solve();
        }
        if true || self.scheduler.ecs.frames_since >= 1 {
            let frame = SolversFrame::new(self);
            frame.solve();
        }
        if true || self.scheduler.ecs.frames_since >= 1 {
            let frame = GpuFrame::new(self);
            frame.solve();
        }
        if true || self.scheduler.ecs.frames_since >= 1 {
            let frame = UserFrame::new(self);
            frame.solve();
        }
    }
}