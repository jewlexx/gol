use std::time::{Duration, SystemTime};

use winit::{event::Event, event_loop::ControlFlow};

use gol::*;

use window::Window;
use world::World;

struct Timer {
    last: SystemTime,
    current_delay: Duration,
    delay: Duration,
}

impl Timer {
    pub fn new(delay: Duration) -> Self {
        Self {
            last: SystemTime::now(),
            current_delay: delay,
            delay,
        }
    }

    pub fn tick(&mut self) -> bool {
        let now = SystemTime::now();
        let last = self.last;
        self.last = now;

        let since_last = now.duration_since(last).unwrap();

        if let Some(rem) = self.current_delay.checked_sub(since_last) {
            self.current_delay =
                Duration::from_millis((rem.as_millis() % self.delay.as_millis()) as u64);
            println!("{:?}", rem);

            true
        } else {
            self.current_delay -= since_last;
            false
        }
    }
}

fn main() {
    let (window, mut pixels) = Window::new();

    let mut world = World::new();
    world.some_alive();

    let mut tick_timer = Timer::new(Duration::from_secs(1));

    window.event_loop.run(move |event, target, control_flow| {
        if tick_timer.tick() {
            world.tick();
            window.window.request_redraw();
        }

        if let Event::RedrawRequested(_) = event {
            if let Err(err) = pixels.render() {
                *control_flow = ControlFlow::Exit;
                return;
            }
        }

        // Handle input events
        // if input.update(&event) {
        //     // Close events
        //     if input.key_pressed(VirtualKeyCode::Escape) || input.close_requested() {
        //         *control_flow = ControlFlow::Exit;
        //         return;
        //     }

        //     // Resize the window
        //     if let Some(size) = input.window_resized() {
        //         if let Err(err) = pixels.resize_surface(size.width, size.height) {
        //             log_error("pixels.resize_surface", err);
        //             *control_flow = ControlFlow::Exit;
        //             return;
        //         }
        //     }

        //     // Update internal state and request a redraw
        //     world.update();
        //     window.request_redraw();
        // }
    });
}
