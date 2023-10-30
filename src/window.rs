use pixels::{Pixels, SurfaceTexture};
use winit::{
    dpi::LogicalSize,
    event::Event,
    event_loop::{ControlFlow, EventLoop, EventLoopWindowTarget},
    window::{Window as WinitWindow, WindowBuilder},
};

pub const WIDTH: u32 = 320;
pub const HEIGHT: u32 = 240;
// pub const BOX_SIZE: i16 = 64;

pub struct Window {
    pub event_loop: EventLoop<()>,
    pub window: WinitWindow,
}

impl Window {
    pub fn new() -> (Self, Pixels) {
        let event_loop = EventLoop::new();

        let window = WindowBuilder::new()
            .with_title("Conway's Game Of Life")
            .with_inner_size(LogicalSize::new(WIDTH, HEIGHT))
            .with_resizable(false)
            .build(&event_loop)
            .expect("constructed window");

        let pixels = {
            let window_size = window.inner_size();
            let surface_texture =
                SurfaceTexture::new(window_size.width, window_size.height, &window);
            Pixels::new(WIDTH, HEIGHT, surface_texture).unwrap()
        };

        (Self { event_loop, window }, pixels)
    }

    pub fn run<F: 'static + FnMut(Event<'_, ()>, &EventLoopWindowTarget<()>, &mut ControlFlow)>(
        self,
        event_handler: F,
    ) {
        self.event_loop.run(event_handler)
    }
}
