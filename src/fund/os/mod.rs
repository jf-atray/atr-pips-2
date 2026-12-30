use std::{default, mem, sync, thread, time};

use log::info;
use winit::{
    dpi, event_loop::ActiveEventLoop, window::{Window, WindowAttributes},
};

#[derive(Default, Debug)]
pub enum ProcessState {
    #[default]
    Boot,
    Woke(sync::Arc<Window>, DisplayInformation),
}

//not 100% on inverting this way but
//i feel like we can have a fixed history
//for events and crush em
#[derive(Default, Clone, Debug)]
pub struct ProcessRequests {
    pub redraw: bool,
}

#[derive(Default, Clone, Debug)]
pub struct DisplayInformation {
    physical_size: dpi::PhysicalSize<u32>,
    monitor_framerate: time::Duration,
}

#[derive(Debug)]
pub struct ProcessPortal<F: AsyncFnMut(&sync::Arc<Window>, &DisplayInformation, &ActiveEventLoop) -> ()> {
    frame: F, //todo, who does the framerate throttling?
    //probs rename frame into more 'epsilon' name and assume becomes smallest possible dur
    requests: ProcessRequests,
    state: ProcessState,
    last_frame: time::Instant,
    target_framerate: Option<time::Duration>, //comes down from the game's preference
    
}
impl<F: AsyncFnMut(&sync::Arc<Window>, &DisplayInformation, &ActiveEventLoop) -> ()> ProcessPortal<F> {
    pub fn new(frame: F) -> Self {
        let requests = ProcessRequests::default();
        let state = ProcessState::default();
        let last_frame = time::Instant::now();
        let target_framerate = None;
        Self {
            frame,
            requests,
            state,
            last_frame,
            target_framerate,
        }
    }
    pub fn window_attributes() -> WindowAttributes {
        WindowAttributes::default()
            .with_title("atr-pips-2")
            .with_inner_size(dpi::LogicalSize::new(800, 600))
    }
    pub fn resume_boot(
        &mut self,
        event_loop: &ActiveEventLoop,
    ) -> Option<ProcessState> {
        let window = event_loop.create_window(Self::window_attributes()).unwrap();

        let physical_size = window.inner_size();
        let monitor_framehertz = 1.0
            / (window
                .current_monitor()
                .unwrap()
                .refresh_rate_millihertz()
                .unwrap() as f32);
        let monitor_framerate = time::Duration::from_secs_f32(monitor_framehertz);
        let display = DisplayInformation {
            physical_size,
            monitor_framerate,
        };
        

        //winit window is mut &self.
        let heap_window = sync::Arc::new(window);

        event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
        Some(ProcessState::Woke(heap_window, display))
    }
    pub fn resume_woke(
        &mut self,
        event_loop: &ActiveEventLoop,
    ) -> Option<ProcessState> {
        None
    }
}
impl<F: AsyncFnMut(&sync::Arc<Window>, &DisplayInformation, &ActiveEventLoop) -> ()> winit::application::ApplicationHandler<ProcessState> for ProcessPortal<F> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        info!(".. resuming `ProcessPortal`");

        if let Some(state) = match self.state {
            ProcessState::Boot => self.resume_boot(event_loop),
            ProcessState::Woke(..) => self.resume_woke(event_loop),
        } {
            self.state = state;
        }
    }

    //we'll run our code 1:1 with each pump of the event queue,
    //which implies "in theory" we can run other updates off-schedule of the presenter
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        //ENTER-> we've finished pumping the event loop.

        let ProcessState::Woke(window, info) = &self.state else {
            return;
        };
        (self.frame)(gpu, event_loop); //ok YES make gpu sisters right now, because,
        //we don't want to funnel the ASYNC through into the solver level when we just
        //want to check for future completion each poll.

        let target_framerate = match &self.state {
            ProcessState::Boot => std::time::Duration::from_secs(1), //what to do on BOOT? cant eat CPU forever
            ProcessState::Woke(_, display_information, ..) => {
                display_information.monitor_framerate
            }
        };

        //EXIT-> throw us within ear-shot of the next frame so CPU can sleep.
        //no point polling faster if we don't draw faster anyway
        let now = time::Instant::now();
        let busy_time = now - self.last_frame;
        let sleep_time =
            target_framerate.saturating_sub(busy_time + time::Duration::from_millis(1));
        if sleep_time > time::Duration::ZERO {
            thread::sleep(sleep_time);
        }
        self.last_frame = time::Instant::now();
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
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
        event_loop: &ActiveEventLoop,
        cause: winit::event::StartCause,
    ) {
        let _ = (event_loop, cause);
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, event: ProcessState) {
        let old_state = mem::replace(&mut self.state, event);
        //just being explicit here, consider old window handles
        drop(old_state);
    }

    fn device_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        let _ = (event_loop, device_id, event);
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        let _ = event_loop;
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        let _ = event_loop;
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        let _ = event_loop;
    }
}
