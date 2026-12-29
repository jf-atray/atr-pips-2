use std::{default, sync};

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

#[derive(Default, Clone, Debug)]
pub struct ProcessPortal {
    state: ProcessState,
}
impl ProcessPortal {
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
impl winit::application::ApplicationHandler<ProcessState> for ProcessPortal {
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

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            winit::event::WindowEvent::ActivationTokenDone { serial, token } => {}
            winit::event::WindowEvent::Resized(physical_size) => {}
            winit::event::WindowEvent::Moved(physical_position) => {}
            winit::event::WindowEvent::CloseRequested => {}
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
            winit::event::WindowEvent::RedrawRequested => {}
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
        let _ = (event_loop, event);
    }

    fn device_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        let _ = (event_loop, device_id, event);
    }

    fn about_to_wait(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let _ = event_loop;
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
