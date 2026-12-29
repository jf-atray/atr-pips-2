use winit::event_loop;

use crate::fund::os::ProcessPortal;

#[allow(dead_code)]
#[allow(unused)]
mod fund;
mod demo;

fn main() {
    println!(".. opening User");
    let mut event_loop_opt = event_loop::EventLoop::with_user_event();

    let event_loop = event_loop_opt.build().unwrap();
    let loop_proxy = event_loop.create_proxy();

    let os_handle = event_loop.owned_display_handle();
    
    let mut user_handle = ProcessPortal::default();

    event_loop.run_app(&mut user_handle).unwrap();

}
