use std::{
    sync::Condvar,
    thread,
    time::{Duration, Instant},
};

use winit::event_loop;

use crate::fund::{domain::Domain, os::ProcessPortal};

mod demo;
#[allow(dead_code)]
#[allow(unused)]
mod fund;

fn main() {
    println!(".. opening User");
    let mut event_loop_opt = event_loop::EventLoop::with_user_event();

    let event_loop = event_loop_opt.build().unwrap();
    let loop_proxy = event_loop.create_proxy();

    let os_handle = event_loop.owned_display_handle();

    let mut domain = Domain::new();

    let mut i = 0;
    let mut user_handle = ProcessPortal::new(move || {
        i += 1;
        println!("wait {i:?}");
    });

    event_loop.run_app(&mut user_handle).unwrap();
}
