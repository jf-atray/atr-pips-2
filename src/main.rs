#![feature(option_get_or_try_insert_with)]
#[allow(dead_code)]
#[allow(unused)]

use std::{
    sync::Condvar,
    thread,
    time::{Duration, Instant},
};

use winit::event_loop;

use crate::fund::{domain::Domain, os::ProcessPortal};

mod demo;
mod fund;

fn main() {

    println!(".. opening User");
    let mut event_loop_opt = event_loop::EventLoop::with_user_event();

    let event_loop = event_loop_opt.build().unwrap();
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);

    let loop_proxy = event_loop.create_proxy();

    let os_handle = event_loop.owned_display_handle();

    let mut domain = Domain::new();
    
    let mut user_handle = ProcessPortal::new(move |mut gpu, event_loop| {

        //for now pass it down but eventually should make domain/app neighbours in memory not dependent
        println!("work");
        
        domain.solve_frame(&mut gpu, event_loop);
        
        // completely fake work saturation
        thread::sleep(Duration::from_millis(10));
    });

    event_loop.run_app(&mut user_handle).unwrap();
}
