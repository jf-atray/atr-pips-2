use std::{
    default, mem, sync,
    task::{Context, Waker},
    thread, time,
};

use log::info;
use wgpu::{
    Adapter, Device, DeviceDescriptor, Instance, InstanceDescriptor, Queue, RequestAdapterError, RequestAdapterOptions, RequestAdapterOptionsBase, RequestDeviceError, Surface, SurfaceTarget,
};
use winit::{
    dpi,
    event_loop::ActiveEventLoop,
    window::{Window, WindowAttributes},
};

#[derive(Default)]
pub enum ProcessState {
    #[default]
    Boot,
    Woke(sync::Arc<Window>, DisplayInformation), //here, don't force all these and put ur invariant here
    Adapting(
        sync::Arc<Window>,
        DisplayInformation,
        Instance,
        std::pin::Pin<Box<dyn Future<Output = Result<Adapter, RequestAdapterError>>>>,
        Surface<'static>,
    ),
    Devicing(
        sync::Arc<Window>,
        DisplayInformation,
        Instance,
        Adapter,
        std::pin::Pin<Box<dyn Future<Output = Result<(Device, Queue), RequestDeviceError>>>>,
        Surface<'static>,
    ),
    Adapted(
        sync::Arc<Window>,
        DisplayInformation,
        Instance,
        Adapter,
        Surface<'static>,
        Device,//yes this is out of hand
        Queue,
    ),
}
pub struct GpuView<'frame> {
    pub display: &'frame mut DisplayInformation,
    pub instance: &'frame mut Instance,
    pub adapter: &'frame mut Adapter,
    pub surface: &'frame mut Surface<'static>,
    pub device: &'frame mut Device,
    pub queue: &'frame mut Queue,
}

#[derive(Default, Clone)]
pub struct DisplayInformation {
    physical_size: dpi::PhysicalSize<u32>,
    monitor_framerate: time::Duration,
}

pub struct ProcessPortal<F: FnMut(GpuView, &ActiveEventLoop) -> ()> {
    frame: F, //todo, who does the framerate throttling?
    //probs rename frame into more 'epsilon' name and assume becomes smallest possible dur
    state: ProcessState,
    last_frame: time::Instant,
    target_framerate: Option<time::Duration>, //comes down from the game's preference
}
impl<F: FnMut(GpuView, &ActiveEventLoop) -> ()> ProcessPortal<F> {
    pub fn new(frame: F) -> Self {
        let state = ProcessState::default();
        let last_frame = time::Instant::now();
        let target_framerate = None;
        Self {
            frame,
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
    pub fn resume_boot(&mut self, event_loop: &ActiveEventLoop) -> () {
        println!(".. resuming Boot");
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
        
        self.state = ProcessState::Woke(heap_window, display)
    }
    pub fn resume_woke(&mut self, event_loop: &ActiveEventLoop) -> () {
        println!(".. resuming Woke");
        let ProcessState::Woke(..) = self.state else {
            return;
        };
        let ProcessState::Woke(window, info) = mem::take(&mut self.state) else {
            panic!()
        };

        let heaped = Box::new(event_loop.owned_display_handle());
        let desc = InstanceDescriptor {
            ..InstanceDescriptor::new_with_display_handle(heaped)
        };
        let instance = Instance::new(desc);

        let surface = instance
            .create_surface(SurfaceTarget::from_window_without_display(window.clone()))
            .unwrap();
        let options = RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        };
        
        let m = instance.request_adapter(&options);

        
        self.state = ProcessState::Adapting(window, info, instance, Box::pin(m), surface);
    }
    pub fn resume_adapting(&mut self, _event_loop: &ActiveEventLoop) -> () {
        println!(".. resuming Adapting");
        let ProcessState::Adapting(_, _, _, a, ..) = &mut self.state else {
            return;
        };
        let waker = Waker::noop();
        let mut ctx = Context::from_waker(waker);
        let std::task::Poll::Ready(adapter) = a.as_mut().poll(&mut ctx) else {
            return;
        };

        let ProcessState::Adapting(w, ifn, is, _, s) = mem::take(&mut self.state) else {
            panic!()
        };

        let adapter = adapter.unwrap();
        let options = DeviceDescriptor {

            ..Default::default()
        };
        let device = adapter.request_device(&options);
        self.state = ProcessState::Devicing(w, ifn, is, adapter, Box::pin(device), s);
    }
    pub fn resume_devicing(&mut self, _event_loop: &ActiveEventLoop) -> () {
        println!(".. resuming Devicing");
        let ProcessState::Devicing(_, _, _, _, d, ..) = &mut self.state else {
            return;
        };
        let waker = Waker::noop();
        let mut ctx = Context::from_waker(waker);//todo, poll isn't polling it's blocking!!
        let std::task::Poll::Ready(task) = d.as_mut().poll(&mut ctx) else {
            return;
        };

        let ProcessState::Devicing(w, ifn, is, a, _, s) = mem::take(&mut self.state) else {
            panic!()
        };//i know very unholy.
        let task = task.unwrap();
        self.state = ProcessState::Adapted(w, ifn, is, a, s, task.0, task.1);
    }
    pub fn resume_adapted(&mut self, _event_loop: &ActiveEventLoop) -> () {}
}

impl<F: FnMut(GpuView, &ActiveEventLoop) -> ()>
    winit::application::ApplicationHandler<ProcessState> for ProcessPortal<F>
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        println!(".. resuming `ProcessPortal`");

        match self.state {//todo, RESUME only applies to the wnd hand, the rest of this state needs be
            //async solved on its own time.
            ProcessState::Boot => self.resume_boot(event_loop),
            ProcessState::Woke(..) => self.resume_woke(event_loop),
            ProcessState::Adapting(..) => self.resume_adapting(event_loop),
            ProcessState::Devicing(..) => self.resume_devicing(event_loop),
            ProcessState::Adapted(..) => self.resume_adapted(event_loop),
        }

        
    }

    //we'll run our code 1:1 with each pump of the event queue,
    //which implies "in theory" we can run other updates off-schedule of the presenter
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        //ENTER-> we've finished pumping the event loop.
        
        let ProcessState::Adapted(window, display, instance, adapter, surface, device, queue) =
            &mut self.state
        else {
            self.resumed(event_loop);//v naughty
            return;
        };
        let view = GpuView {
            display,
            adapter,
            instance,
            surface,
            device,
            queue
        };
        (self.frame)(view, event_loop); //ok YES make gpu sisters right now, because,
        //we don't want to funnel the ASYNC through into the solver level when we just
        //want to check for future completion each poll.

        

        let target_framerate = match &self.state {
            ProcessState::Boot => std::time::Duration::from_secs(1), //what to do on BOOT? cant eat CPU forever
            ProcessState::Woke(_, display_information, ..)
            | ProcessState::Adapting(_, display_information, ..)
            | ProcessState::Adapted(_, display_information, ..) 
            | ProcessState::Devicing(_, display_information, ..) => {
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
            winit::event::WindowEvent::RedrawRequested => {}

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
    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: winit::event::StartCause) {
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
