use std::{default, mem, sync, thread, time};

use log::info;
use winit::{
    dpi,
    window::{Window, WindowAttributes},
};

#[derive(Default, Clone, Debug)]
pub enum ProcessState {
    #[default]
    Boot,
    Woke(sync::Arc<Window>),
}

//not 100% on inverting this way but
//i feel like we can have a fixed history
//for events and crush em
#[derive(Default, Clone, Debug)]
pub struct ProcessRequests {
    pub redraw: bool,
}

#[derive(Clone, Debug)]
pub struct ProcessPortal<F: FnMut() -> ()> {
    frame: F, //todo, who does the framerate throttling?
    //probs rename frame into more 'epsilon' name and assume becomes smallest possible dur
    requests: ProcessRequests,
    state: ProcessState,
    last_frame: time::Instant
}
impl<F: FnMut() -> ()> ProcessPortal<F> {
    pub fn new(frame: F) -> Self {
        let requests = ProcessRequests::default();
        let state = ProcessState::default();
        let last_frame = time::Instant::now();
        Self { frame, requests, state, last_frame }
    }
    pub fn window_attributes() -> WindowAttributes {
        WindowAttributes::default()
            .with_title("atr-pips-2")
            .with_inner_size(dpi::LogicalSize::new(800, 600))
    }
    pub fn resume_boot(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
    ) -> Option<ProcessState> {
        let window = event_loop.create_window(Self::window_attributes()).unwrap();

        //winit window is mut &self.
        let heap_window = sync::Arc::new(window);
        Some(ProcessState::Woke(heap_window))
    }
    pub fn resume_woke(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
    ) -> Option<ProcessState> {
        None
    }
}
impl<F: FnMut() -> ()> winit::application::ApplicationHandler<ProcessState> for ProcessPortal<F> {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        info!(".. resuming `ProcessPortal`");

        if let Some(state) = match self.state {
            ProcessState::Boot => self.resume_boot(event_loop),
            ProcessState::Woke(_) => self.resume_woke(event_loop),
        } {
            self.state = state;
        }

        event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
    }

    //we'll run our code 1:1 with each pump of the event queue,
    //which implies "in theory" we can run other updates off-schedule of the presenter
    fn about_to_wait(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        //ENTER-> we've finished pumping the event loop.
        let _ = event_loop;
        (self.frame)();


        //EXIT-> throw us within ear-shot of the next frame so CPU can sleep.
        //no point polling faster if we don't draw faster anyway
        let now = time::Instant::now();
        let busy_time = now - self.last_frame;
        let sleep_time = time::Duration::from_secs_f32(1.0 / 60.0).saturating_sub(busy_time + time::Duration::from_millis(1));
        if sleep_time > time::Duration::ZERO {
            thread::sleep(sleep_time);
        }
        self.last_frame = time::Instant::now();
        
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            winit::event::WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            winit::event::WindowEvent::RedrawRequested => {
                self.requests.redraw = true;
            }

            winit::event::WindowEvent::ActivationTokenDone { serial, token } => {}
            winit::event::WindowEvent::Resized(physical_size) => {}
            winit::event::WindowEvent::Moved(physical_position) => {}

            winit::event::WindowEvent::Destroyed => {}
            winit::event::WindowEvent::DroppedFile(path_buf) => {}
            winit::event::WindowEvent::HoveredFile(path_buf) => {}
            winit::event::WindowEvent::HoveredFileCancelled => {}
            winit::event::WindowEvent::Focused(_) => {}
            winit::event::WindowEvent::KeyboardInput {
                device_id,
                event,
                is_synthetic,
            } => {}
            winit::event::WindowEvent::ModifiersChanged(modifiers) => {}
            winit::event::WindowEvent::Ime(ime) => {}
            winit::event::WindowEvent::CursorMoved {
                device_id,
                position,
            } => {}
            winit::event::WindowEvent::CursorEntered { device_id } => {}
            winit::event::WindowEvent::CursorLeft { device_id } => {}
            winit::event::WindowEvent::MouseWheel {
                device_id,
                delta,
                phase,
            } => {}
            winit::event::WindowEvent::MouseInput {
                device_id,
                state,
                button,
            } => {}
            winit::event::WindowEvent::PinchGesture {
                device_id,
                delta,
                phase,
            } => {}
            winit::event::WindowEvent::PanGesture {
                device_id,
                delta,
                phase,
            } => {}
            winit::event::WindowEvent::DoubleTapGesture { device_id } => {}
            winit::event::WindowEvent::RotationGesture {
                device_id,
                delta,
                phase,
            } => {}
            winit::event::WindowEvent::TouchpadPressure {
                device_id,
                pressure,
                stage,
            } => {}
            winit::event::WindowEvent::AxisMotion {
                device_id,
                axis,
                value,
            } => {}
            winit::event::WindowEvent::Touch(touch) => {}
            winit::event::WindowEvent::ScaleFactorChanged {
                scale_factor,
                inner_size_writer,
            } => {}
            winit::event::WindowEvent::ThemeChanged(theme) => {}
            winit::event::WindowEvent::Occluded(_) => {}
        }
    }

    //=========opt-ins=========//
    fn new_events(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        cause: winit::event::StartCause,
    ) {
        let _ = (event_loop, cause);
    }

    fn user_event(&mut self, event_loop: &winit::event_loop::ActiveEventLoop, event: ProcessState) {
        let _ = (event_loop);
        let old_state = mem::replace(&mut self.state, event);
        //just being explicit here, consider old window handles
        drop(old_state);
    }

    fn device_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        let _ = (event_loop, device_id, event);
    }

    fn suspended(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let _ = event_loop;
    }

    fn exiting(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let _ = event_loop;
    }

    fn memory_warning(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let _ = event_loop;
    }
}
